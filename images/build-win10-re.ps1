[CmdletBinding()]
param(
    [string]$Profile = "win10-re",
    [string]$Iso = "",
    [string]$Out = "images/out"
)

$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $Out | Out-Null

$tools = @("capa", "floss", "pe-sieve", "tshark", "cdb")
$vm = Join-Path $Out "$Profile.vhdx"

New-VHD -Path $vm -SizeBytes 60GB -Dynamic | Out-Null
New-VM -Name $Profile -MemoryStartupBytes 6GB -VHDPath $vm -Generation 2 | Out-Null
Set-VMProcessor -VMName $Profile -Count 4
Set-VMDvdDrive -VMName $Profile -Path $Iso

Write-Output "install Windows, then install: $($tools -join ', ')"
Write-Output "copy vivarium-agent.exe into the guest and set it to start with the system"
Write-Output "finish with: Checkpoint-VM -Name $Profile -SnapshotName clean-baseline"
