[CmdletBinding()]
param(
    [string]$Version,
    [string]$Dir = (Join-Path $env:LOCALAPPDATA 'Programs\blt'),
    [switch]$NoLoop
)

$ErrorActionPreference = 'Stop'
$releases = if ($env:BLT_RELEASES_URL) { $env:BLT_RELEASES_URL.TrimEnd('/') } else { 'https://github.com/EntropyLogix/Billet/releases' }
$work = Join-Path ([IO.Path]::GetTempPath()) ('blt-install-' + [guid]::NewGuid().ToString('N'))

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
        $loopSource = Join-Path $binary.DirectoryName 'loop'
        if (-not (Test-Path -LiteralPath (Join-Path $loopSource 'install.sh'))) {
            Write-Output "blt $Version has no blt-loop; install blt-loop from a newer release or from a clone"
        } else {
            $loopDir = Join-Path $Dir 'loop'
            $staged = Join-Path $Dir ('.loop-' + [guid]::NewGuid().ToString('N'))
            Copy-Item -LiteralPath $loopSource -Destination $staged -Recurse
            if (Test-Path -LiteralPath $loopDir) { Remove-Item -LiteralPath $loopDir -Recurse -Force }
            Move-Item -LiteralPath $staged -Destination $loopDir
            $script = (Join-Path $loopDir 'install.sh').Replace('\', '/').Replace("'", "'\''")
            Write-Output 'blt-loop needs Git Bash or WSL. To install it, run this in Git Bash:'
            Write-Output "Next: sh '$script'"
        }
    }
} finally {
    if (Test-Path $work) { Remove-Item -Recurse -Force $work }
}
