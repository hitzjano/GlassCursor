<#
Installs the glass cursor for the current user. No administrator rights needed.

  irm https://raw.githubusercontent.com/hitzjano/GlassCursor/main/install.ps1 | iex

With options:

  & ([scriptblock]::Create((irm https://raw.githubusercontent.com/hitzjano/GlassCursor/main/install.ps1))) -Size 48 -Strength 150
  & ([scriptblock]::Create((irm https://raw.githubusercontent.com/hitzjano/GlassCursor/main/install.ps1))) -Uninstall
#>
param(
    [ValidateRange(24, 96)][int]$Size = 32,
    [ValidateRange(0, 200)][int]$Strength = 120,
    [switch]$Uninstall,
    [string]$Source = 'https://github.com/hitzjano/GlassCursor/releases/latest/download'
)

& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    $folder = Join-Path $env:LOCALAPPDATA 'Programs\GlassCursor'
    $exe = Join-Path $folder 'glass-cursor.exe'
    $autostart = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'

    function Stop-GlassCursor {
        if (-not (Test-Path $exe)) { return }
        Start-Process $exe '--stop' -Wait
        $running = Get-Process glass-cursor -ErrorAction SilentlyContinue | Where-Object Path -eq $exe
        if ($running) { $running | Wait-Process -Timeout 5 }
    }

    if ($Uninstall) {
        Stop-GlassCursor
        Remove-ItemProperty $autostart GlassCursor -ErrorAction SilentlyContinue
        if (Test-Path $folder) { Remove-Item $folder -Recurse -Force }
        Write-Host 'Glass cursor removed. Your own cursors are back.'
        return
    }

    if ([Environment]::OSVersion.Version.Build -lt 22000) {
        Write-Warning 'Made for Windows 11. Older versions are not tested.'
    }
    $arch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64' -or $env:PROCESSOR_ARCHITEW6432 -eq 'ARM64') { 'arm64' } else { 'x64' }
    $name = "glass-cursor-$arch.exe"
    $download = Join-Path ([IO.Path]::GetTempPath()) "$([guid]::NewGuid()).exe"
    try {
        Write-Host "Downloading $name ..."
        Invoke-WebRequest "$Source/$name" -OutFile $download -UseBasicParsing
        $sums = (Invoke-WebRequest "$Source/$name.sha256" -UseBasicParsing).Content
        if ($sums -is [byte[]]) { $sums = [Text.Encoding]::ASCII.GetString($sums) }
        $hash = (Get-FileHash $download -Algorithm SHA256).Hash
        if ($hash -ne ($sums.Trim() -split '\s+')[0]) { throw 'The checksum does not match. Nothing was installed.' }

        Stop-GlassCursor
        New-Item $folder -ItemType Directory -Force | Out-Null
        Move-Item $download $exe -Force
    } finally {
        if (Test-Path $download) { Remove-Item $download -Force }
    }

    $options = "--size $Size --strength $Strength"
    if (-not (Test-Path $autostart)) { New-Item $autostart -Force | Out-Null }
    New-ItemProperty $autostart GlassCursor -Value "`"$exe`" $options" -PropertyType String -Force | Out-Null
    Start-Process $exe $options
    Write-Host 'Done. The glass cursor is running and starts when you log in.'
}
