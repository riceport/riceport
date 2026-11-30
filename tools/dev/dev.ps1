[CmdletBinding()]
param(
    [ValidateSet('status','setup','sync','publish','configure','build','installer','test-installer')]
    [string]$Action = 'status',
    [string]$Branch = 'sync/2026-11-30',
    [string]$QtSdk = $env:RICEPORT_QT_SDK,
    [string]$Cli11 = $env:RICEPORT_CLI11,
    [ValidateSet('msvc','clang')][string]$Compiler = 'msvc',
    [ValidateRange(1,64)][int]$Jobs = 4,
    [switch]$InstallDependencies
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$qtVersion = '6.11.2'
$cliTag = 'v2.5.0'
$rustVersion = '1.97.1'

function Run([string]$Exe, [string[]]$Arguments) {
    & $Exe @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Exe failed ($LASTEXITCODE): $($Arguments -join ' ')" }
}
function Git([string]$Path, [string[]]$Arguments) {
    Run 'git.exe' (@('-C', $Path) + $Arguments)
}
function Clean([string]$Path) {
    if (@(Git $Path @('status','--porcelain')).Count) {
        throw "Uncommitted work in $Path. Commit or stash it explicitly before syncing."
    }
}
function Read-Lock {
    $rows = @(Get-Content (Join-Path $root 'sources.lock') | Where-Object { $_.Trim() } | ForEach-Object {
        $parts = $_.Trim() -split '\s+'
        if ($parts.Count -ne 3 -or $parts[0] -notin @('quickshell','ii') -or $parts[2] -notmatch '^[0-9a-f]{40}$') {
            throw "Invalid sources.lock entry: $_"
        }
        [pscustomobject]@{ Name=$parts[0]; Url=$parts[1]; Sha=$parts[2]; Path=(Join-Path $root $parts[0]) }
    })
    if ($rows.Count -ne 2 -or @($rows.Name | Sort-Object -Unique).Count -ne 2) { throw 'Expected two distinct sources.lock entries' }
    $rows
}
function Find-First([string[]]$Candidates,[string]$Marker) {
    foreach ($candidate in $Candidates) {
        if ($candidate -and (Test-Path -LiteralPath (Join-Path $candidate $Marker) -PathType Leaf)) {
            return (Resolve-Path -LiteralPath $candidate).Path
        }
    }
}
function Find-Tools {
    $parent = Split-Path $root -Parent
    $qtSuffix = "6.11.2\msvc2022_64"
    $script:QtSdk = Find-First @($QtSdk,(Join-Path $root "toolchain\qt\$qtSuffix"),(Join-Path $parent "ii-windows-migration\Qt\$qtSuffix"),(Join-Path $parent "ii-qt-sdk\$qtSuffix"),"C:\Qt\$qtSuffix") 'lib\cmake\Qt6\Qt6Config.cmake'
    $script:Cli11 = Find-First @($Cli11,(Join-Path $root 'toolchain\CLI11'),(Join-Path $parent 'ii-windows-migration\CLI11'),(Join-Path $parent 'ii-build-deps\CLI11'),'C:\CLI11') 'include\CLI\CLI.hpp'
    $script:vs = $null
    $vswhere = Join-Path ([Environment]::GetEnvironmentVariable('ProgramFiles(x86)')) 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (Test-Path -LiteralPath $vswhere) {
        $script:vs = @(& $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath) | Select-Object -First 1
    }
}
function Import-Vs {
    if (!$vs) { throw 'Install Visual Studio 2022 Build Tools with Desktop development with C++, Windows SDK, CMake and Ninja.' }
    $vcvars = Join-Path $vs 'VC\Auxiliary\Build\vcvars64.bat'
    $batch = Join-Path $env:TEMP ('riceport-vs-' + [guid]::NewGuid().ToString() + '.cmd')
    try {
        [IO.File]::WriteAllLines($batch, @('@echo off', ('call "{0}" >nul' -f $vcvars), 'if errorlevel 1 exit /b 1', 'set'), [Text.Encoding]::Default)
        $lines = & cmd.exe /d /c call $batch
        if ($LASTEXITCODE -ne 0) { throw 'vcvars64 failed' }
    } finally { Remove-Item -LiteralPath $batch -ErrorAction SilentlyContinue }
    foreach ($line in $lines) {
        if ($line -match '^([^=]+)=(.*)$') { [Environment]::SetEnvironmentVariable($Matches[1],$Matches[2],'Process') }
    }
    $env:PATH = (Join-Path $vs 'Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin') + ';' + (Join-Path $vs 'Common7\IDE\CommonExtensions\Microsoft\CMake\Ninja') + ';' + $env:PATH
    if ($Compiler -eq 'clang') {
        $llvm = Join-Path $vs 'VC\Tools\Llvm\x64\bin'
        if (Test-Path $llvm) { $env:PATH = "$llvm;$env:PATH" }
    }
}
function Prepare-Sources {
    foreach ($row in Read-Lock) {
        if (!(Test-Path -LiteralPath $row.Path)) {
            Run 'git.exe' @('clone','--no-checkout','--branch',$Branch,$row.Url,$row.Path)
            Git $row.Path @('checkout','--detach',$row.Sha)
            Git $row.Path @('switch','-C',$Branch,$row.Sha)
        } else {
            if (!(Test-Path (Join-Path $row.Path '.git'))) { throw "Not a Git checkout: $($row.Path)" }
            Clean $row.Path
            $url = Git $row.Path @('remote','get-url','origin')
            if (($url -replace '\.git$','') -ne ($row.Url -replace '\.git$','')) { throw "Unexpected origin in $($row.Path): $url" }
            $currentBranch = Git $row.Path @('branch','--show-current')
            if ($currentBranch -ne $Branch) { throw "Expected $Branch in $($row.Path), got $currentBranch" }
            Git $row.Path @('fetch','origin',$Branch)
            Git $row.Path @('merge','--ff-only',$row.Sha)
        }
        if ((Git $row.Path @('rev-parse','HEAD')) -ne $row.Sha) { throw "Local commits do not match sources.lock: $($row.Path)" }
        Git $row.Path @('submodule','update','--init','--recursive')
    }
}
function Show-Status {
    Write-Host "Workspace: $root"
    foreach ($path in @($root) + @(Read-Lock | ForEach-Object {$_.Path})) {
        if (Test-Path (Join-Path $path '.git')) {
            Write-Host "--- $path"
            Git $path @('status','--short','--branch')
            Git $path @('log','-1','--oneline')
        } else { Write-Host "Missing checkout: $path" }
    }
    Write-Host "Visual Studio: $vs"
    Write-Host "Qt $qtVersion SDK: $QtSdk"
    Write-Host ("CLI11 {0}: {1}" -f $cliTag,$Cli11)
    if (Get-Command rustup -ErrorAction SilentlyContinue) { Run 'rustup' @('toolchain','list') } else { Write-Host 'Rustup missing' }
}
function Prepare-Dependencies {
    if (!$vs) { throw 'Visual Studio C++ Build Tools missing; install them first.' }
    if (!$QtSdk) {
        if (!$InstallDependencies) { throw 'Qt SDK missing. Run setup -InstallDependencies, or provide -QtSdk.' }
        $venv = Join-Path $root 'toolchain\python'
        Run 'py' @('-3.12','-m','venv',$venv)
        $python = Join-Path $venv 'Scripts\python.exe'
        Run $python @('-m','pip','install','aqtinstall @ git+https://github.com/miurahr/aqtinstall@076e1659807d0b362a3ed684d54c2e9c775eb9c7')
        Run $python @('-m','aqt','install-qt','windows','desktop',$qtVersion,'win64_msvc2022_64','-m','qt5compat','qtimageformats','qtpositioning','qtshadertools','-O',(Join-Path $root 'toolchain\qt'))
    }
    if (!$Cli11) {
        if (!$InstallDependencies) { throw 'CLI11 missing. Run setup -InstallDependencies, or provide -Cli11.' }
        Run 'git.exe' @('clone','--depth','1','--branch',$cliTag,'https://github.com/CLIUtils/CLI11.git',(Join-Path $root 'toolchain\CLI11'))
    }
    if ($InstallDependencies) {
        Run 'rustup' @('toolchain','install',$rustVersion,'--profile','minimal','--target','x86_64-pc-windows-msvc')
    }
    Find-Tools
    if (!$QtSdk -or !$Cli11) { throw 'SDK discovery failed after setup' }
    if (Test-Path (Join-Path $Cli11 '.git')) {
        $tag = Git $Cli11 @('describe','--tags','--exact-match','HEAD')
        if ($tag -ne $cliTag) { throw "CLI11 is $tag, expected $cliTag" }
    }
}
Find-Tools
switch ($Action) {
    'status' { Show-Status }
    'setup' {
        Prepare-Sources
        Prepare-Dependencies
        Show-Status
    }
    'sync' {
        Clean $root
        foreach ($row in Read-Lock) { if (Test-Path (Join-Path $row.Path '.git')) { Clean $row.Path } }
        if ((Git $root @('branch','--show-current')) -ne $Branch) { throw "Expected $Branch in the Riceport checkout" }
        Git $root @('pull','--ff-only','origin',$Branch)
        Prepare-Sources
        Show-Status
    }
    'publish' {
        # Publish only reviewed, committed source changes. Never push main or a tag.
        if ($Branch -notlike 'sync/*') { throw 'Publish requires a sync/* branch' }
        Clean $root
        if ((Git $root @('branch','--show-current')) -ne $Branch) { throw "Expected $Branch in the Riceport checkout" }
        $rows = @(Read-Lock)
        foreach ($row in $rows) {
            Clean $row.Path
            if ((Git $row.Path @('branch','--show-current')) -ne $Branch) { throw "Unexpected branch in $($row.Path)" }
            $url = Git $row.Path @('remote','get-url','origin')
            if (($url -replace '\.git$','') -ne ($row.Url -replace '\.git$','')) { throw "Unexpected origin in $($row.Path)" }
        }
        $lines = @()
        foreach ($row in $rows) {
            Git $row.Path @('push','origin',"HEAD:refs/heads/$Branch")
            $sha = Git $row.Path @('rev-parse','HEAD')
            $lines += "$($row.Name) $($row.Url) $sha"
        }
        [IO.File]::WriteAllText((Join-Path $root 'sources.lock'), (($lines -join "`n") + "`n"), (New-Object Text.UTF8Encoding($false)))
        Git $root @('add','--','sources.lock')
        if (@(Git $root @('diff','--cached','--name-only')).Count) {
            Git $root @('commit','-m','Pin synchronized development sources [skip ci]')
        }
        Git $root @('push','origin',"HEAD:refs/heads/$Branch")
        Show-Status
    }
    { $_ -in @('configure','build') } {
        if (!(Test-Path (Join-Path $root 'quickshell\CMakeLists.txt'))) { throw 'Run setup first' }
        Prepare-Dependencies
        Import-Vs
        $cc = if ($Compiler -eq 'clang') {'clang-cl'} else {'cl'}
        $build = Join-Path $root "build\qs-$Compiler"
        Run 'cmake' @('-S',(Join-Path $root 'quickshell'),'-B',$build,'-G','Ninja','-DCMAKE_BUILD_TYPE=RelWithDebInfo',"-DCMAKE_C_COMPILER=$cc","-DCMAKE_CXX_COMPILER=$cc","-DCMAKE_PREFIX_PATH=$QtSdk","-DCLI11_INCLUDE_DIR=$Cli11\include",'-DQS_PRODUCT_NAME=Riceport','-DQS_COMPANY_NAME=Riceport','-DQS_WINDOWS_ROOT=Riceport','-DQS_AUTOSTART_NAME=Riceport','-DQS_AUTOSTART_DESCRIPTION=Starts Riceport when you sign in.','-DQS_AUTOSTART_ARGS=-n -c shell',"-DQS_VERSION_FILE=$root\VERSION")
        if ($Action -eq 'build') { Run 'cmake' @('--build',$build,'--parallel',"$Jobs") }
    }
    { $_ -in @('installer','test-installer') } {
        Import-Vs
        Push-Location (Join-Path $root 'installer')
        try {
            if ($Action -eq 'installer') {
                Run 'cargo' @("+$rustVersion",'build','--release','--locked','--target','x86_64-pc-windows-msvc','-p','riceport-setup')
            } else {
                Run 'cargo' @("+$rustVersion",'test','--locked','--target','x86_64-pc-windows-msvc','-p','iiw-setup-core')
            }
        } finally { Pop-Location }
    }
}
