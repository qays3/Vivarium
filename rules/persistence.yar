rule persistence_api_surface
{
    meta:
        author = "vivarium"
        description = "Imports commonly used to install persistence on Windows"
    strings:
        $run_key = "Software\\Microsoft\\Windows\\CurrentVersion\\Run" ascii wide
        $svc = "CreateServiceW" ascii
        $task = "ITaskService" ascii wide
        $wmi = "__EventFilter" ascii wide
    condition:
        uint16(0) == 0x5A4D and 2 of them
}

rule packed_high_entropy_section
{
    meta:
        author = "vivarium"
        description = "Classic packer section names"
    strings:
        $upx0 = "UPX0" ascii
        $upx1 = "UPX1" ascii
        $aspack = ".aspack" ascii
        $themida = ".themida" ascii
    condition:
        uint16(0) == 0x5A4D and any of them
}
