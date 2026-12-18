[CmdletBinding()]
param(
    [string]$Version,
    [string]$Dir = (Join-Path $env:LOCALAPPDATA 'Programs\blt'),
    [string]$Alias,
    [switch]$NoLoop
)

$ErrorActionPreference = 'Stop'
$aliasGiven = $PSBoundParameters.ContainsKey('Alias')
if ($aliasGiven -and $NoLoop) {
    Write-Output 'refusing alias: -Alias cannot be used with -NoLoop'
    Write-Output 'Next: omit -NoLoop or install without an alias'
    exit 1
}
$releases = if ($env:BLT_RELEASES_URL) { $env:BLT_RELEASES_URL.TrimEnd('/') } else { 'https://github.com/EntropyLogix/Billet/releases' }
$work = Join-Path ([IO.Path]::GetTempPath()) ('blt-install-' + [guid]::NewGuid().ToString('N'))

function Invoke-LoopSkill {
    param([string]$Binary, [string[]]$SkillArguments)
    $previousInternal = $env:BLT_LOOP_INTERNAL
    $env:BLT_LOOP_INTERNAL = '1'
    try {
        $PSNativeCommandUseErrorActionPreference = $false
        & $Binary @SkillArguments
        $script:skillExitCode = $LASTEXITCODE
    } finally {
        if ($null -eq $previousInternal) {
            Remove-Item Env:BLT_LOOP_INTERNAL -ErrorAction SilentlyContinue
        } else {
            $env:BLT_LOOP_INTERNAL = $previousInternal
        }
    }
}

try {
    New-Item -ItemType Directory -Path $work | Out-Null
    $arch = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
    $target = switch ($arch) {
        'X64' { 'x86_64-pc-windows-msvc' }
        'Arm64' { 'aarch64-pc-windows-msvc' }
        default { throw "no release for Windows architecture $arch" }
    }

    if (-not $Version) {
        # HttpWebRequest is available in Windows PowerShell 5.1 and PowerShell 7.
        # Disable automatic redirects so both versions expose the tag URL.
        $request = [Net.HttpWebRequest]::Create("$releases/latest")
        $request.AllowAutoRedirect = $false
        try {
            $response = $request.GetResponse()
        } catch [Net.WebException] {
            $response = $_.Exception.Response
        }
        if (-not $response) { throw "cannot find the latest release at $releases" }
        try {
            $location = $response.Headers['Location']
            if ($location) {
                $location = [Uri]::new([Uri]$request.RequestUri, $location)
                $Version = [IO.Path]::GetFileName($location.AbsolutePath)
            } elseif ($response.ResponseUri) {
                $Version = [IO.Path]::GetFileName($response.ResponseUri.AbsolutePath)
            }
        } finally {
            $response.Dispose()
        }
    }
    $Version = $Version.TrimStart('v')
    if (-not $Version) { throw 'release version is empty' }

    $archive = "blt-$Version-$target.zip"
    $checksums = Join-Path $work 'SHA256SUMS'
    $archivePath = Join-Path $work $archive
    Invoke-WebRequest -Uri "$releases/download/v$Version/SHA256SUMS" -OutFile $checksums
    Invoke-WebRequest -Uri "$releases/download/v$Version/$archive" -OutFile $archivePath
    $line = Get-Content $checksums | Where-Object { $_ -match "\s$([regex]::Escape($archive))$" } | Select-Object -First 1
    if (-not $line) { throw "SHA256SUMS has no entry for $archive" }
    $expected = ($line -split '\s+')[0].ToLowerInvariant()
    $actual = (Get-FileHash $archivePath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $expected) { throw "checksum mismatch for $archive; nothing installed" }

    $extract = Join-Path $work 'extract'
    Expand-Archive -LiteralPath $archivePath -DestinationPath $extract
    $binary = Get-ChildItem -Path $extract -Filter blt.exe -Recurse -File | Select-Object -First 1
    if (-not $binary) { throw "$archive does not contain blt.exe" }

    $loopRoot = Join-Path $binary.DirectoryName 'loop'
    $loopBinary = Join-Path $loopRoot 'bin/loop.exe'
    $loopPresent = Test-Path -LiteralPath $loopBinary
    if ($aliasGiven) {
        if (-not $loopPresent) {
            Write-Output "refusing alias `"$Alias`": blt-loop binary is missing from the archive"
            Write-Output 'Next: install.ps1 -Alias NAME'
            exit 1
        }
        $aliasPath = Join-Path $work 'alias'
        [IO.File]::WriteAllText($aliasPath, $Alias, [Text.UTF8Encoding]::new($false))
        $skillArgs = @(
            '__skill', 'check',
            "--home=$HOME",
            '--agents=claude,codex,agy,opencode,pi',
            "--alias-file=$aliasPath",
            '--next=install.ps1 -Alias NAME'
        )
        if ($env:CLAUDE_CONFIG_DIR) {
            $skillArgs += "--claude-config-dir=$env:CLAUDE_CONFIG_DIR"
        }
        if ($env:XDG_CONFIG_HOME) {
            $skillArgs += "--xdg-config-home=$env:XDG_CONFIG_HOME"
        }
        if ($env:PI_CODING_AGENT_DIR) {
            $skillArgs += "--pi-agent-dir=$env:PI_CODING_AGENT_DIR"
        }
        Invoke-LoopSkill $loopBinary $skillArgs
        if ($script:skillExitCode -ne 0) { exit $script:skillExitCode }
    }

    $destination = Join-Path $Dir 'blt.exe'
    New-Item -ItemType Directory -Force -Path $Dir | Out-Null
    $temp = Join-Path $Dir ('.blt-' + [guid]::NewGuid().ToString('N') + '.exe')
    Copy-Item $binary.FullName $temp
    Move-Item -Force $temp $destination

    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    $parts = @($userPath -split ';' | Where-Object { $_ })
    if ($parts -notcontains $Dir) {
        [Environment]::SetEnvironmentVariable('Path', (($parts + $Dir) -join ';'), 'User')
    }
    $env:Path = "$Dir;$env:Path"
    Write-Output "installed blt $Version to $destination"

    if (-not $NoLoop) {
        if (-not $loopPresent -or -not (Test-Path -LiteralPath (Join-Path $loopRoot 'SKILL.md'))) {
            Write-Output "blt $Version has no blt-loop; install blt-loop from a newer release or from a clone"
        } else {
            $skillArgs = @(
                '__skill', 'install',
                "--home=$HOME",
                '--agents=claude,codex,agy,opencode,pi',
                "--source=$loopRoot",
                "--binary=$loopBinary",
                '--binary-name=loop.exe',
                "--version=$Version",
                '--source-installer=https://github.com/EntropyLogix/Billet#install'
            )
            if ($env:CLAUDE_CONFIG_DIR) {
                $skillArgs += "--claude-config-dir=$env:CLAUDE_CONFIG_DIR"
            }
            if ($env:XDG_CONFIG_HOME) {
                $skillArgs += "--xdg-config-home=$env:XDG_CONFIG_HOME"
            }
            if ($env:PI_CODING_AGENT_DIR) {
                $skillArgs += "--pi-agent-dir=$env:PI_CODING_AGENT_DIR"
            }
            if ($aliasGiven) {
                $skillArgs += "--alias-file=$aliasPath"
                $skillArgs += '--next=install.ps1 -Alias NAME'
            }
            Invoke-LoopSkill $loopBinary $skillArgs
            if ($script:skillExitCode -ne 0) { exit $script:skillExitCode }
            $loopDestination = Join-Path $Dir 'blt-loop.exe'
            $tempLoop = Join-Path $Dir ('.blt-loop-' + [guid]::NewGuid().ToString('N') + '.exe')
            Copy-Item -LiteralPath $loopBinary -Destination $tempLoop
            Move-Item -Force -LiteralPath $tempLoop -Destination $loopDestination
            Write-Output "installed blt-loop to $loopDestination"
        }
    }
} finally {
    if (Test-Path $work) { Remove-Item -Recurse -Force $work }
}
