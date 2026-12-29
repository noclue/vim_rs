// Auto-generated enums

/// The Vcenter.Vm.GuestOS enumerated type defines the valid guest operating system types used for configuring a virtual machine.
///
/// Possible values:
///   - `DOS`: MS-DOS.
///   - `WIN_31`: Windows 3.1
///   - `WIN_95`: Windows 95
///   - `WIN_98`: Windows 98
///   - `WIN_ME`: Windows Millennium Edition
///   - `WIN_NT`: Windows NT 4
///   - `WIN_2000_PRO`: Windows 2000 Professional
///   - `WIN_2000_SERV`: Windows 2000 Server
///   - `WIN_2000_ADV_SERV`: Windows 2000 Advanced Server
///   - `WIN_XP_HOME`: Windows XP Home Edition
///   - `WIN_XP_PRO`: Windows XP Professional
///   - `WIN_XP_PRO_64`: Windows XP Professional Edition (64 bit)
///   - `WIN_NET_WEB`: Windows Server 2003, Web Edition
///   - `WIN_NET_STANDARD`: Windows Server 2003, Standard Edition
///   - `WIN_NET_ENTERPRISE`: Windows Server 2003, Enterprise Edition
///   - `WIN_NET_DATACENTER`: Windows Server 2003, Datacenter Edition
///   - `WIN_NET_BUSINESS`: Windows Small Business Server 2003
///   - `WIN_NET_STANDARD_64`: Windows Server 2003, Standard Edition (64 bit)
///   - `WIN_NET_ENTERPRISE_64`: Windows Server 2003, Enterprise Edition (64 bit)
///   - `WIN_LONGHORN`: Windows Longhorn
///   - `WIN_LONGHORN_64`: Windows Longhorn (64 bit)
///   - `WIN_NET_DATACENTER_64`: Windows Server 2003, Datacenter Edition (64 bit)
///   - `WIN_VISTA`: Windows Vista
///   - `WIN_VISTA_64`: Windows Vista (64 bit)
///   - `WINDOWS_7`: Windows 7
///   - `WINDOWS_7_64`: Windows 7 (64 bit)
///   - `WINDOWS_7_SERVER_64`: Windows Server 2008 R2 (64 bit)
///   - `WINDOWS_8`: Windows 8
///   - `WINDOWS_8_64`: Windows 8 (64 bit)
///   - `WINDOWS_8_SERVER_64`: Windows 8 Server (64 bit)
///   - `WINDOWS_9`: Windows 10
///   - `WINDOWS_9_64`: Windows 10 (64 bit)
///   - `WINDOWS_9_SERVER_64`: Windows 10 Server (64 bit)
///   - `WINDOWS_11_64`: Windows 11 (64 bit)
///
/// This constant was added in __vSphere API 8.0.0.1__.
///   - `WINDOWS_12_64`: Windows 12 (64 bit)
///
/// This constant was added in __vSphere API 8.0.0.1__.
///   - `WINDOWS_HYPERV`: Windows Hyper-V
///   - `WINDOWS_SERVER_2019`: Windows Server 2019
///
/// This constant was added in __vSphere API 7.0.0.0__.
///   - `WINDOWS_SERVER_2021`: Windows Server 2022
///
/// This constant was added in __vSphere API 7.0.1.0__.
///   - `WINDOWS_SERVER_2025`: Windows Server 2025
///
/// This constant was added in __vSphere API 8.0.0.1__.
///   - `FREEBSD`: FreeBSD 10 or earlier
///   - `FREEBSD_64`: FreeBSD 10 x64 or earlier
///   - `FREEBSD_11`: FreeBSD 11
///
/// This constant was added in __vSphere API 6.7__.
///   - `FREEBSD_12`: FreeBSD 12
///
/// This constant was added in __vSphere API 6.7__.
///   - `FREEBSD_13`: FreeBSD 13
///
/// This constant was added in __vSphere API 7.0.1.0__.
///   - `FREEBSD_14`: FreeBSD 14
///
/// This constant was added in __vSphere API 8.0.0.1__.
///   - `FREEBSD_15`: FreeBSD 15 or later
///
/// This constant was added in __vSphere API 9.0.0.0__.
///   - `FREEBSD_11_64`: FreeBSD 11 x64
///
/// This constant was added in __vSphere API 6.7__.
///   - `FREEBSD_12_64`: FreeBSD 12 x64
///
/// This constant was added in __vSphere API 6.7__.
///   - `FREEBSD_13_64`: FreeBSD 13 x64
///
/// This constant was added in __vSphere API 7.0.1.0__.
///   - `FREEBSD_14_64`: FreeBSD 14 x64
///
/// This constant was added in __vSphere API 8.0.0.1__.
///   - `FREEBSD_15_64`: FreeBSD 15 x64 or later
///
/// This constant was added in __vSphere API 9.0.0.0__.
///   - `REDHAT`: Red Hat Linux 2.1
///   - `RHEL_2`: Red Hat Enterprise Linux 2
///   - `RHEL_3`: Red Hat Enterprise Linux 3
///   - `RHEL_3_64`: Red Hat Enterprise Linux 3 (64 bit)
///   - `RHEL_4`: Red Hat Enterprise Linux 4
///   - `RHEL_4_64`: Red Hat Enterprise Linux 4 (64 bit)
///   - `RHEL_5`: Red Hat Enterprise Linux 5
///   - `RHEL_5_64`: Red Hat Enterprise Linux 5 (64 bit)
///   - `RHEL_6`: Red Hat Enterprise Linux 6
///   - `RHEL_6_64`: Red Hat Enterprise Linux 6 (64 bit)
///   - `RHEL_7`: Red Hat Enterprise Linux 7
///   - `RHEL_7_64`: Red Hat Enterprise Linux 7 (64 bit)
///   - `RHEL_8_64`: Red Hat Enterprise Linux 8 (64 bit)
///
/// This constant was added in __vSphere API 6.7__.
///   - `RHEL_9_64`: Red Hat Enterprise Linux 9 (64 bit)
///
/// This constant was added in __vSphere API 7.0.1.0__.
///   - `RHEL_10_64`: Red Hat Enterprise Linux 10 (64 bit)
///
/// This constant was added in __vSphere API 9.0.0.0__.
///   - `CENTOS`: CentOS 4/5
///   - `CENTOS_64`: CentOS 4/5 (64-bit)
///   - `CENTOS_6`: CentOS 6
///   - `CENTOS_6_64`: CentOS 6 (64-bit)
///   - `CENTOS_7`: CentOS 7
///   - `CENTOS_7_64`: CentOS 7 (64-bit)
///   - `CENTOS_8_64`: CentOS 8 (64-bit)
///
/// This constant was added in __vSphere API 6.7__.
///   - `CENTOS_9_64`: CentOS 9 (64-bit)
///
/// This constant was added in __vSphere API 7.0.1.0__.
///   - `ORACLE_LINUX`: Oracle Linux 4/5
///   - `ORACLE_LINUX_64`: Oracle Linux 4/5 (64-bit)
///   - `ORACLE_LINUX_6`: Oracle Linux 6
///   - `ORACLE_LINUX_6_64`: Oracle Linux 6 (64-bit)
///   - `ORACLE_LINUX_7`: Oracle Linux 7
///   - `ORACLE_LINUX_7_64`: Oracle Linux 7 (64-bit)
///   - `ORACLE_LINUX_8_64`: Oracle Linux 8 (64-bit)
///
/// This constant was added in __vSphere API 6.7__.
///   - `ORACLE_LINUX_9_64`: Oracle Linux 9 (64-bit)
///
/// This constant was added in __vSphere API 7.0.1.0__.
///   - `ORACLE_LINUX_10_64`: Oracle Linux 10 (64-bit)
///
/// This constant was added in __vSphere API 9.0.0.0__.
///   - `SUSE`: Suse Linux
///   - `SUSE_64`: Suse Linux (64 bit)
///   - `SLES`: Suse Linux Enterprise Server 9
///   - `SLES_64`: Suse Linux Enterprise Server 9 (64 bit)
///   - `SLES_10`: Suse linux Enterprise Server 10
///   - `SLES_10_64`: Suse Linux Enterprise Server 10 (64 bit)
///   - `SLES_11`: Suse linux Enterprise Server 11
///   - `SLES_11_64`: Suse Linux Enterprise Server 11 (64 bit)
///   - `SLES_12`: Suse linux Enterprise Server 12
///   - `SLES_12_64`: Suse Linux Enterprise Server 12 (64 bit)
///   - `SLES_15_64`: Suse Linux Enterprise Server 15 (64 bit)
///
/// This constant was added in __vSphere API 6.7__.
///   - `SLES_16_64`: Suse Linux Enterprise Server 16 (64 bit)
///
/// This constant was added in __vSphere API 7.0.1.0__.
///   - `NLD_9`: Novell Linux Desktop 9
///   - `OES`: Open Enterprise Server
///   - `SJDS`: Sun Java Desktop System
///   - `MANDRAKE`: Mandrake Linux
///   - `MANDRIVA`: Mandriva Linux
///   - `MANDRIVA_64`: Mandriva Linux (64 bit)
///   - `TURBO_LINUX`: Turbolinux
///   - `TURBO_LINUX_64`: Turbolinux (64 bit)
///   - `UBUNTU`: Ubuntu Linux
///   - `UBUNTU_64`: Ubuntu Linux (64 bit)
///   - `DEBIAN_4`: Debian GNU/Linux 4
///   - `DEBIAN_4_64`: Debian GNU/Linux 4 (64 bit)
///   - `DEBIAN_5`: Debian GNU/Linux 5
///   - `DEBIAN_5_64`: Debian GNU/Linux 5 (64 bit)
///   - `DEBIAN_6`: Debian GNU/Linux 6
///   - `DEBIAN_6_64`: Debian GNU/Linux 6 (64 bit)
///   - `DEBIAN_7`: Debian GNU/Linux 7
///   - `DEBIAN_7_64`: Debian GNU/Linux 7 (64 bit)
///   - `DEBIAN_8`: Debian GNU/Linux 8
///   - `DEBIAN_8_64`: Debian GNU/Linux 8 (64 bit)
///   - `DEBIAN_9`: Debian GNU/Linux 9
///   - `DEBIAN_9_64`: Debian GNU/Linux 9 (64 bit)
///   - `DEBIAN_10`: Debian GNU/Linux 10
///   - `DEBIAN_10_64`: Debian GNU/Linux 10 (64 bit)
///   - `DEBIAN_11`: Debian GNU/Linux 11
///
/// This constant was added in __vSphere API 7.0.0.0__.
///   - `DEBIAN_11_64`: Debian GNU/Linux 11 (64 bit)
///
/// This constant was added in __vSphere API 7.0.0.0__.
///   - `DEBIAN_12`: Debian GNU/Linux 12
///
/// This constant was added in __vSphere API 8.0.0.1__.
///   - `DEBIAN_12_64`: Debian GNU/Linux 12 (64 bit)
///
/// This constant was added in __vSphere API 8.0.0.1__.
///   - `DEBIAN_13`: Debian GNU/Linux 13
///
/// This constant was added in __vSphere API 9.0.0.0__.
///   - `DEBIAN_13_64`: Debian GNU/Linux 13 (64 bit)
///
/// This constant was added in __vSphere API 9.0.0.0__.
///   - `ASIANUX_3`: Asianux Server 3
///   - `ASIANUX_3_64`: Asianux Server 3 (64 bit)
///   - `ASIANUX_4`: Asianux Server 4
///   - `ASIANUX_4_64`: Asianux Server 4 (64 bit)
///   - `ASIANUX_5_64`: Asianux Server 5 (64 bit)
///   - `ASIANUX_7_64`: Asianux Server 7 (64 bit)
///   - `ASIANUX_8_64`: Asianux Server 8 (64 bit)
///
/// This constant was added in __vSphere API 6.7__.
///   - `ASIANUX_9_64`: Asianux Server 9 (64 bit)
///
/// This constant was added in __vSphere API 7.0.1.0__.
///   - `MIRACLELINUX_64`: MIRACLE LINUX (64-bit)
///
/// This constant was added in __vSphere API 9.0.0.0__.
///   - `PARDUS_64`: Pardus (64-bit)
///
/// This constant was added in __vSphere API 9.0.0.0__.
///   - `OPENSUSE`: OpenSUSE Linux
///   - `OPENSUSE_64`: OpenSUSE Linux (64 bit)
///   - `FEDORA`: Fedora Linux
///   - `FEDORA_64`: Fedora Linux (64 bit)
///   - `COREOS_64`: CoreOS Linux (64 bit)
///   - `VMWARE_PHOTON_64`: VMware Photon (64 bit)
///   - `OTHER_24X_LINUX`: Linux 2.4x Kernel
///   - `OTHER_24X_LINUX_64`: Linux 2.4x Kernel (64 bit)
///   - `OTHER_26X_LINUX`: Linux 2.6x Kernel
///   - `OTHER_26X_LINUX_64`: Linux 2.6x Kernel (64 bit)
///   - `OTHER_3X_LINUX`: Linux 3.x Kernel
///   - `OTHER_3X_LINUX_64`: Linux 3.x Kernel (64 bit)
///   - `OTHER_4X_LINUX`: Linux 4.x Kernel
///
/// This constant was added in __vSphere API 6.7__.
///   - `OTHER_4X_LINUX_64`: Linux 4.x Kernel (64 bit)
///
/// This constant was added in __vSphere API 6.7__.
///   - `OTHER_5X_LINUX`: Linux 5.x Kernel
///
/// This constant was added in __vSphere API 7.0.1.0__.
///   - `OTHER_5X_LINUX_64`: Linux 5.x Kernel (64 bit)
///
/// This constant was added in __vSphere API 7.0.1.0__.
///   - `OTHER_6X_LINUX`: Linux 6.x Kernel
///
/// This constant was added in __vSphere API 8.0.0.1__.
///   - `OTHER_6X_LINUX_64`: Linux 6.x Kernel (64 bit)
///
/// This constant was added in __vSphere API 8.0.0.1__.
///   - `OTHER_7X_LINUX`: Linux 7.x Kernel
///
/// This constant was added in __vSphere API 9.0.0.0__.
///   - `OTHER_7X_LINUX_64`: Linux 7.x Kernel (64 bit)
///
/// This constant was added in __vSphere API 9.0.0.0__.
///   - `OTHER_LINUX`: Linux 2.2x Kernel
///   - `GENERIC_LINUX`: Other Linux
///   - `OTHER_LINUX_64`: Linux (64 bit)
///   - `SOLARIS_6`: Solaris 6
///   - `SOLARIS_7`: Solaris 7
///   - `SOLARIS_8`: Solaris 8
///   - `SOLARIS_9`: Solaris 9
///   - `SOLARIS_10`: Solaris 10 (32 bit)
///   - `SOLARIS_10_64`: Solaris 10 (64 bit)
///   - `SOLARIS_11_64`: Solaris 11 (64 bit)
///   - `FUSIONOS_64`: FusionOS (64 bit)
///
/// This constant was added in __vSphere API 9.0.0.0__.
///   - `PROLINUX_64`: ProLinux (64 bit)
///
/// This constant was added in __vSphere API 9.0.0.0__.
///   - `KYLINLINUX_64`: Kylinlinux (64 bit)
///
/// This constant was added in __vSphere API 9.0.0.0__.
///   - `OS2`: OS/2
///   - `ECOMSTATION`: eComStation 1.x
///   - `ECOMSTATION_2`: eComStation 2.0
///   - `NETWARE_4`: Novell NetWare 4
///   - `NETWARE_5`: Novell NetWare 5.1
///   - `NETWARE_6`: Novell NetWare 6.x
///   - `OPENSERVER_5`: SCO OpenServer 5
///   - `OPENSERVER_6`: SCO OpenServer 6
///   - `UNIXWARE_7`: SCO UnixWare 7
///   - `DARWIN`: Mac OS 10.5
///   - `DARWIN_64`: Mac OS 10.5 (64 bit)
///   - `DARWIN_10`: Mac OS 10.6
///   - `DARWIN_10_64`: Mac OS 10.6 (64 bit)
///   - `DARWIN_11`: Mac OS 10.7
///   - `DARWIN_11_64`: Mac OS 10.7 (64 bit)
///   - `DARWIN_12_64`: Mac OS 10.8 (64 bit)
///   - `DARWIN_13_64`: Mac OS 10.9 (64 bit)
///   - `DARWIN_14_64`: Mac OS 10.10 (64 bit)
///   - `DARWIN_15_64`: Mac OS 10.11 (64 bit)
///   - `DARWIN_16_64`: Mac OS 10.12 (64 bit)
///   - `DARWIN_17_64`: Mac OS 10.13 (64 bit)
///
/// This constant was added in __vSphere API 6.7__.
///   - `DARWIN_18_64`: Mac OS 10.14 (64 bit)
///
/// This constant was added in __vSphere API 6.7__.
///   - `DARWIN_19_64`: Mac OS 10.15 (64 bit)
///
/// This constant was added in __vSphere API 7.0.0.0__.
///   - `DARWIN_20_64`: Mac OS 11 (64 bit)
///
/// This constant was added in __vSphere API 7.0.1.0__.
///   - `DARWIN_21_64`: Mac OS 12 (64 bit)
///
/// This constant was added in __vSphere API 7.0.1.0__.
///   - `DARWIN_22_64`: Mac OS 13 (64 bit)
///
/// This constant was added in __vSphere API 8.0.0.1__.
///   - `DARWIN_23_64`: Mac OS 14 (64 bit)
///
/// This constant was added in __vSphere API 8.0.0.1__.
///   - `VMKERNEL`: VMware ESX 4
///   - `VMKERNEL_5`: VMware ESX 5
///   - `VMKERNEL_6`: VMware ESX 6
///   - `VMKERNEL_65`: VMware ESXi 6.5 AND ESXi 6.7.
///   - `VMKERNEL_7`: VMware ESX 7
///
/// This constant was added in __vSphere API 7.0.0.0__.
///   - `VMKERNEL_8`: VMware ESX 8
///
/// This constant was added in __vSphere API 8.0.0.1__.
///   - `VMKERNEL_9`: VMware ESX 9
///
/// This constant was added in __vSphere API 9.0.0.0__.
///   - `AMAZONLINUX2_64`: Amazon Linux 2 (64 bit)
///
/// This constant was added in __vSphere API 6.7.1__.
///   - `AMAZONLINUX3_64`: Amazon Linux 3 (64 bit)
///
/// This constant was added in __vSphere API 7.0.1.0__.
///   - `CRXPOD_1`: CRX Pod 1
///
/// This constant was added in __vSphere API 7.0.0.0__.
///   - `CRXSYS_1`: CRX Sys 1
///
/// This constant was added in __vSphere API 8.0.3.0__.
///   - `ROCKYLINUX_64`: Rocky Linux (64-bit)
///
/// This constant was added in __vSphere API 8.0.0.1__.
///   - `ALMALINUX_64`: AlmaLinux (64-bit)
///
/// This constant was added in __vSphere API 8.0.0.1__.
///   - `OTHER`: Other Operating System
///   - `OTHER_64`: Other Operating System (64 bit)
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum GuestOs {
    /// MS-DOS.
    Dos,
    /// Windows 3.1
    Win31,
    /// Windows 95
    Win95,
    /// Windows 98
    Win98,
    /// Windows Millennium Edition
    WinMe,
    /// Windows NT 4
    WinNt,
    /// Windows 2000 Professional
    Win2000Pro,
    /// Windows 2000 Server
    Win2000Serv,
    /// Windows 2000 Advanced Server
    Win2000AdvServ,
    /// Windows XP Home Edition
    WinXpHome,
    /// Windows XP Professional
    WinXpPro,
    /// Windows XP Professional Edition (64 bit)
    WinXpPro64,
    /// Windows Server 2003, Web Edition
    WinNetWeb,
    /// Windows Server 2003, Standard Edition
    WinNetStandard,
    /// Windows Server 2003, Enterprise Edition
    WinNetEnterprise,
    /// Windows Server 2003, Datacenter Edition
    WinNetDatacenter,
    /// Windows Small Business Server 2003
    WinNetBusiness,
    /// Windows Server 2003, Standard Edition (64 bit)
    WinNetStandard64,
    /// Windows Server 2003, Enterprise Edition (64 bit)
    WinNetEnterprise64,
    /// Windows Longhorn
    WinLonghorn,
    /// Windows Longhorn (64 bit)
    WinLonghorn64,
    /// Windows Server 2003, Datacenter Edition (64 bit)
    WinNetDatacenter64,
    /// Windows Vista
    WinVista,
    /// Windows Vista (64 bit)
    WinVista64,
    /// Windows 7
    Windows7,
    /// Windows 7 (64 bit)
    Windows764,
    /// Windows Server 2008 R2 (64 bit)
    Windows7Server64,
    /// Windows 8
    Windows8,
    /// Windows 8 (64 bit)
    Windows864,
    /// Windows 8 Server (64 bit)
    Windows8Server64,
    /// Windows 10
    Windows9,
    /// Windows 10 (64 bit)
    Windows964,
    /// Windows 10 Server (64 bit)
    Windows9Server64,
    /// Windows 11 (64 bit)
    ///
    /// This constant was added in __vSphere API 8.0.0.1__.
    Windows1164,
    /// Windows 12 (64 bit)
    ///
    /// This constant was added in __vSphere API 8.0.0.1__.
    Windows1264,
    /// Windows Hyper-V
    WindowsHyperv,
    /// Windows Server 2019
    ///
    /// This constant was added in __vSphere API 7.0.0.0__.
    WindowsServer2019,
    /// Windows Server 2022
    ///
    /// This constant was added in __vSphere API 7.0.1.0__.
    WindowsServer2021,
    /// Windows Server 2025
    ///
    /// This constant was added in __vSphere API 8.0.0.1__.
    WindowsServer2025,
    /// FreeBSD 10 or earlier
    Freebsd,
    /// FreeBSD 10 x64 or earlier
    Freebsd64,
    /// FreeBSD 11
    ///
    /// This constant was added in __vSphere API 6.7__.
    Freebsd11,
    /// FreeBSD 12
    ///
    /// This constant was added in __vSphere API 6.7__.
    Freebsd12,
    /// FreeBSD 13
    ///
    /// This constant was added in __vSphere API 7.0.1.0__.
    Freebsd13,
    /// FreeBSD 14
    ///
    /// This constant was added in __vSphere API 8.0.0.1__.
    Freebsd14,
    /// FreeBSD 15 or later
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    Freebsd15,
    /// FreeBSD 11 x64
    ///
    /// This constant was added in __vSphere API 6.7__.
    Freebsd1164,
    /// FreeBSD 12 x64
    ///
    /// This constant was added in __vSphere API 6.7__.
    Freebsd1264,
    /// FreeBSD 13 x64
    ///
    /// This constant was added in __vSphere API 7.0.1.0__.
    Freebsd1364,
    /// FreeBSD 14 x64
    ///
    /// This constant was added in __vSphere API 8.0.0.1__.
    Freebsd1464,
    /// FreeBSD 15 x64 or later
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    Freebsd1564,
    /// Red Hat Linux 2.1
    Redhat,
    /// Red Hat Enterprise Linux 2
    Rhel2,
    /// Red Hat Enterprise Linux 3
    Rhel3,
    /// Red Hat Enterprise Linux 3 (64 bit)
    Rhel364,
    /// Red Hat Enterprise Linux 4
    Rhel4,
    /// Red Hat Enterprise Linux 4 (64 bit)
    Rhel464,
    /// Red Hat Enterprise Linux 5
    Rhel5,
    /// Red Hat Enterprise Linux 5 (64 bit)
    Rhel564,
    /// Red Hat Enterprise Linux 6
    Rhel6,
    /// Red Hat Enterprise Linux 6 (64 bit)
    Rhel664,
    /// Red Hat Enterprise Linux 7
    Rhel7,
    /// Red Hat Enterprise Linux 7 (64 bit)
    Rhel764,
    /// Red Hat Enterprise Linux 8 (64 bit)
    ///
    /// This constant was added in __vSphere API 6.7__.
    Rhel864,
    /// Red Hat Enterprise Linux 9 (64 bit)
    ///
    /// This constant was added in __vSphere API 7.0.1.0__.
    Rhel964,
    /// Red Hat Enterprise Linux 10 (64 bit)
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    Rhel1064,
    /// CentOS 4/5
    Centos,
    /// CentOS 4/5 (64-bit)
    Centos64,
    /// CentOS 6
    Centos6,
    /// CentOS 6 (64-bit)
    Centos664,
    /// CentOS 7
    Centos7,
    /// CentOS 7 (64-bit)
    Centos764,
    /// CentOS 8 (64-bit)
    ///
    /// This constant was added in __vSphere API 6.7__.
    Centos864,
    /// CentOS 9 (64-bit)
    ///
    /// This constant was added in __vSphere API 7.0.1.0__.
    Centos964,
    /// Oracle Linux 4/5
    OracleLinux,
    /// Oracle Linux 4/5 (64-bit)
    OracleLinux64,
    /// Oracle Linux 6
    OracleLinux6,
    /// Oracle Linux 6 (64-bit)
    OracleLinux664,
    /// Oracle Linux 7
    OracleLinux7,
    /// Oracle Linux 7 (64-bit)
    OracleLinux764,
    /// Oracle Linux 8 (64-bit)
    ///
    /// This constant was added in __vSphere API 6.7__.
    OracleLinux864,
    /// Oracle Linux 9 (64-bit)
    ///
    /// This constant was added in __vSphere API 7.0.1.0__.
    OracleLinux964,
    /// Oracle Linux 10 (64-bit)
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    OracleLinux1064,
    /// Suse Linux
    Suse,
    /// Suse Linux (64 bit)
    Suse64,
    /// Suse Linux Enterprise Server 9
    Sles,
    /// Suse Linux Enterprise Server 9 (64 bit)
    Sles64,
    /// Suse linux Enterprise Server 10
    Sles10,
    /// Suse Linux Enterprise Server 10 (64 bit)
    Sles1064,
    /// Suse linux Enterprise Server 11
    Sles11,
    /// Suse Linux Enterprise Server 11 (64 bit)
    Sles1164,
    /// Suse linux Enterprise Server 12
    Sles12,
    /// Suse Linux Enterprise Server 12 (64 bit)
    Sles1264,
    /// Suse Linux Enterprise Server 15 (64 bit)
    ///
    /// This constant was added in __vSphere API 6.7__.
    Sles1564,
    /// Suse Linux Enterprise Server 16 (64 bit)
    ///
    /// This constant was added in __vSphere API 7.0.1.0__.
    Sles1664,
    /// Novell Linux Desktop 9
    Nld9,
    /// Open Enterprise Server
    Oes,
    /// Sun Java Desktop System
    Sjds,
    /// Mandrake Linux
    Mandrake,
    /// Mandriva Linux
    Mandriva,
    /// Mandriva Linux (64 bit)
    Mandriva64,
    /// Turbolinux
    TurboLinux,
    /// Turbolinux (64 bit)
    TurboLinux64,
    /// Ubuntu Linux
    Ubuntu,
    /// Ubuntu Linux (64 bit)
    Ubuntu64,
    /// Debian GNU/Linux 4
    Debian4,
    /// Debian GNU/Linux 4 (64 bit)
    Debian464,
    /// Debian GNU/Linux 5
    Debian5,
    /// Debian GNU/Linux 5 (64 bit)
    Debian564,
    /// Debian GNU/Linux 6
    Debian6,
    /// Debian GNU/Linux 6 (64 bit)
    Debian664,
    /// Debian GNU/Linux 7
    Debian7,
    /// Debian GNU/Linux 7 (64 bit)
    Debian764,
    /// Debian GNU/Linux 8
    Debian8,
    /// Debian GNU/Linux 8 (64 bit)
    Debian864,
    /// Debian GNU/Linux 9
    Debian9,
    /// Debian GNU/Linux 9 (64 bit)
    Debian964,
    /// Debian GNU/Linux 10
    Debian10,
    /// Debian GNU/Linux 10 (64 bit)
    Debian1064,
    /// Debian GNU/Linux 11
    ///
    /// This constant was added in __vSphere API 7.0.0.0__.
    Debian11,
    /// Debian GNU/Linux 11 (64 bit)
    ///
    /// This constant was added in __vSphere API 7.0.0.0__.
    Debian1164,
    /// Debian GNU/Linux 12
    ///
    /// This constant was added in __vSphere API 8.0.0.1__.
    Debian12,
    /// Debian GNU/Linux 12 (64 bit)
    ///
    /// This constant was added in __vSphere API 8.0.0.1__.
    Debian1264,
    /// Debian GNU/Linux 13
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    Debian13,
    /// Debian GNU/Linux 13 (64 bit)
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    Debian1364,
    /// Asianux Server 3
    Asianux3,
    /// Asianux Server 3 (64 bit)
    Asianux364,
    /// Asianux Server 4
    Asianux4,
    /// Asianux Server 4 (64 bit)
    Asianux464,
    /// Asianux Server 5 (64 bit)
    Asianux564,
    /// Asianux Server 7 (64 bit)
    Asianux764,
    /// Asianux Server 8 (64 bit)
    ///
    /// This constant was added in __vSphere API 6.7__.
    Asianux864,
    /// Asianux Server 9 (64 bit)
    ///
    /// This constant was added in __vSphere API 7.0.1.0__.
    Asianux964,
    /// MIRACLE LINUX (64-bit)
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    Miraclelinux64,
    /// Pardus (64-bit)
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    Pardus64,
    /// OpenSUSE Linux
    Opensuse,
    /// OpenSUSE Linux (64 bit)
    Opensuse64,
    /// Fedora Linux
    Fedora,
    /// Fedora Linux (64 bit)
    Fedora64,
    /// CoreOS Linux (64 bit)
    Coreos64,
    /// VMware Photon (64 bit)
    VmwarePhoton64,
    /// Linux 2.4x Kernel
    Other24XLinux,
    /// Linux 2.4x Kernel (64 bit)
    Other24XLinux64,
    /// Linux 2.6x Kernel
    Other26XLinux,
    /// Linux 2.6x Kernel (64 bit)
    Other26XLinux64,
    /// Linux 3.x Kernel
    Other3XLinux,
    /// Linux 3.x Kernel (64 bit)
    Other3XLinux64,
    /// Linux 4.x Kernel
    ///
    /// This constant was added in __vSphere API 6.7__.
    Other4XLinux,
    /// Linux 4.x Kernel (64 bit)
    ///
    /// This constant was added in __vSphere API 6.7__.
    Other4XLinux64,
    /// Linux 5.x Kernel
    ///
    /// This constant was added in __vSphere API 7.0.1.0__.
    Other5XLinux,
    /// Linux 5.x Kernel (64 bit)
    ///
    /// This constant was added in __vSphere API 7.0.1.0__.
    Other5XLinux64,
    /// Linux 6.x Kernel
    ///
    /// This constant was added in __vSphere API 8.0.0.1__.
    Other6XLinux,
    /// Linux 6.x Kernel (64 bit)
    ///
    /// This constant was added in __vSphere API 8.0.0.1__.
    Other6XLinux64,
    /// Linux 7.x Kernel
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    Other7XLinux,
    /// Linux 7.x Kernel (64 bit)
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    Other7XLinux64,
    /// Linux 2.2x Kernel
    OtherLinux,
    /// Other Linux
    GenericLinux,
    /// Linux (64 bit)
    OtherLinux64,
    /// Solaris 6
    Solaris6,
    /// Solaris 7
    Solaris7,
    /// Solaris 8
    Solaris8,
    /// Solaris 9
    Solaris9,
    /// Solaris 10 (32 bit)
    Solaris10,
    /// Solaris 10 (64 bit)
    Solaris1064,
    /// Solaris 11 (64 bit)
    Solaris1164,
    /// FusionOS (64 bit)
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    Fusionos64,
    /// ProLinux (64 bit)
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    Prolinux64,
    /// Kylinlinux (64 bit)
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    Kylinlinux64,
    /// OS/2
    Os2,
    /// eComStation 1.x
    Ecomstation,
    /// eComStation 2.0
    Ecomstation2,
    /// Novell NetWare 4
    Netware4,
    /// Novell NetWare 5.1
    Netware5,
    /// Novell NetWare 6.x
    Netware6,
    /// SCO OpenServer 5
    Openserver5,
    /// SCO OpenServer 6
    Openserver6,
    /// SCO UnixWare 7
    Unixware7,
    /// Mac OS 10.5
    Darwin,
    /// Mac OS 10.5 (64 bit)
    Darwin64,
    /// Mac OS 10.6
    Darwin10,
    /// Mac OS 10.6 (64 bit)
    Darwin1064,
    /// Mac OS 10.7
    Darwin11,
    /// Mac OS 10.7 (64 bit)
    Darwin1164,
    /// Mac OS 10.8 (64 bit)
    Darwin1264,
    /// Mac OS 10.9 (64 bit)
    Darwin1364,
    /// Mac OS 10.10 (64 bit)
    Darwin1464,
    /// Mac OS 10.11 (64 bit)
    Darwin1564,
    /// Mac OS 10.12 (64 bit)
    Darwin1664,
    /// Mac OS 10.13 (64 bit)
    ///
    /// This constant was added in __vSphere API 6.7__.
    Darwin1764,
    /// Mac OS 10.14 (64 bit)
    ///
    /// This constant was added in __vSphere API 6.7__.
    Darwin1864,
    /// Mac OS 10.15 (64 bit)
    ///
    /// This constant was added in __vSphere API 7.0.0.0__.
    Darwin1964,
    /// Mac OS 11 (64 bit)
    ///
    /// This constant was added in __vSphere API 7.0.1.0__.
    Darwin2064,
    /// Mac OS 12 (64 bit)
    ///
    /// This constant was added in __vSphere API 7.0.1.0__.
    Darwin2164,
    /// Mac OS 13 (64 bit)
    ///
    /// This constant was added in __vSphere API 8.0.0.1__.
    Darwin2264,
    /// Mac OS 14 (64 bit)
    ///
    /// This constant was added in __vSphere API 8.0.0.1__.
    Darwin2364,
    /// VMware ESX 4
    Vmkernel,
    /// VMware ESX 5
    Vmkernel5,
    /// VMware ESX 6
    Vmkernel6,
    /// VMware ESXi 6.5 AND ESXi 6.7.
    Vmkernel65,
    /// VMware ESX 7
    ///
    /// This constant was added in __vSphere API 7.0.0.0__.
    Vmkernel7,
    /// VMware ESX 8
    ///
    /// This constant was added in __vSphere API 8.0.0.1__.
    Vmkernel8,
    /// VMware ESX 9
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    Vmkernel9,
    /// Amazon Linux 2 (64 bit)
    ///
    /// This constant was added in __vSphere API 6.7.1__.
    Amazonlinux264,
    /// Amazon Linux 3 (64 bit)
    ///
    /// This constant was added in __vSphere API 7.0.1.0__.
    Amazonlinux364,
    /// CRX Pod 1
    ///
    /// This constant was added in __vSphere API 7.0.0.0__.
    Crxpod1,
    /// CRX Sys 1
    ///
    /// This constant was added in __vSphere API 8.0.3.0__.
    Crxsys1,
    /// Rocky Linux (64-bit)
    ///
    /// This constant was added in __vSphere API 8.0.0.1__.
    Rockylinux64,
    /// AlmaLinux (64-bit)
    ///
    /// This constant was added in __vSphere API 8.0.0.1__.
    Almalinux64,
    /// Other Operating System
    Other,
    /// Other Operating System (64 bit)
    Other64,
    /// Enumeration value not known at compile time.
    Other_(String),
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown: string_variant
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    fn midiserde_classify(midiserde_text: &::core::primitive::str) -> GuestOs {
        const KEYS: &[(&::core::primitive::str, ::core::primitive::usize)] = &[
            ("ALMALINUX_64", 0usize),
            ("AMAZONLINUX2_64", 1usize),
            ("AMAZONLINUX3_64", 2usize),
            ("ASIANUX_3", 3usize),
            ("ASIANUX_3_64", 4usize),
            ("ASIANUX_4", 5usize),
            ("ASIANUX_4_64", 6usize),
            ("ASIANUX_5_64", 7usize),
            ("ASIANUX_7_64", 8usize),
            ("ASIANUX_8_64", 9usize),
            ("ASIANUX_9_64", 10usize),
            ("CENTOS", 11usize),
            ("CENTOS_6", 12usize),
            ("CENTOS_64", 13usize),
            ("CENTOS_6_64", 14usize),
            ("CENTOS_7", 15usize),
            ("CENTOS_7_64", 16usize),
            ("CENTOS_8_64", 17usize),
            ("CENTOS_9_64", 18usize),
            ("COREOS_64", 19usize),
            ("CRXPOD_1", 20usize),
            ("CRXSYS_1", 21usize),
            ("DARWIN", 22usize),
            ("DARWIN_10", 23usize),
            ("DARWIN_10_64", 24usize),
            ("DARWIN_11", 25usize),
            ("DARWIN_11_64", 26usize),
            ("DARWIN_12_64", 27usize),
            ("DARWIN_13_64", 28usize),
            ("DARWIN_14_64", 29usize),
            ("DARWIN_15_64", 30usize),
            ("DARWIN_16_64", 31usize),
            ("DARWIN_17_64", 32usize),
            ("DARWIN_18_64", 33usize),
            ("DARWIN_19_64", 34usize),
            ("DARWIN_20_64", 35usize),
            ("DARWIN_21_64", 36usize),
            ("DARWIN_22_64", 37usize),
            ("DARWIN_23_64", 38usize),
            ("DARWIN_64", 39usize),
            ("DEBIAN_10", 40usize),
            ("DEBIAN_10_64", 41usize),
            ("DEBIAN_11", 42usize),
            ("DEBIAN_11_64", 43usize),
            ("DEBIAN_12", 44usize),
            ("DEBIAN_12_64", 45usize),
            ("DEBIAN_13", 46usize),
            ("DEBIAN_13_64", 47usize),
            ("DEBIAN_4", 48usize),
            ("DEBIAN_4_64", 49usize),
            ("DEBIAN_5", 50usize),
            ("DEBIAN_5_64", 51usize),
            ("DEBIAN_6", 52usize),
            ("DEBIAN_6_64", 53usize),
            ("DEBIAN_7", 54usize),
            ("DEBIAN_7_64", 55usize),
            ("DEBIAN_8", 56usize),
            ("DEBIAN_8_64", 57usize),
            ("DEBIAN_9", 58usize),
            ("DEBIAN_9_64", 59usize),
            ("DOS", 60usize),
            ("ECOMSTATION", 61usize),
            ("ECOMSTATION_2", 62usize),
            ("FEDORA", 63usize),
            ("FEDORA_64", 64usize),
            ("FREEBSD", 65usize),
            ("FREEBSD_11", 66usize),
            ("FREEBSD_11_64", 67usize),
            ("FREEBSD_12", 68usize),
            ("FREEBSD_12_64", 69usize),
            ("FREEBSD_13", 70usize),
            ("FREEBSD_13_64", 71usize),
            ("FREEBSD_14", 72usize),
            ("FREEBSD_14_64", 73usize),
            ("FREEBSD_15", 74usize),
            ("FREEBSD_15_64", 75usize),
            ("FREEBSD_64", 76usize),
            ("FUSIONOS_64", 77usize),
            ("GENERIC_LINUX", 78usize),
            ("KYLINLINUX_64", 79usize),
            ("MANDRAKE", 80usize),
            ("MANDRIVA", 81usize),
            ("MANDRIVA_64", 82usize),
            ("MIRACLELINUX_64", 83usize),
            ("NETWARE_4", 84usize),
            ("NETWARE_5", 85usize),
            ("NETWARE_6", 86usize),
            ("NLD_9", 87usize),
            ("OES", 88usize),
            ("OPENSERVER_5", 89usize),
            ("OPENSERVER_6", 90usize),
            ("OPENSUSE", 91usize),
            ("OPENSUSE_64", 92usize),
            ("ORACLE_LINUX", 93usize),
            ("ORACLE_LINUX_10_64", 94usize),
            ("ORACLE_LINUX_6", 95usize),
            ("ORACLE_LINUX_64", 96usize),
            ("ORACLE_LINUX_6_64", 97usize),
            ("ORACLE_LINUX_7", 98usize),
            ("ORACLE_LINUX_7_64", 99usize),
            ("ORACLE_LINUX_8_64", 100usize),
            ("ORACLE_LINUX_9_64", 101usize),
            ("OS2", 102usize),
            ("OTHER", 103usize),
            ("OTHER_24X_LINUX", 104usize),
            ("OTHER_24X_LINUX_64", 105usize),
            ("OTHER_26X_LINUX", 106usize),
            ("OTHER_26X_LINUX_64", 107usize),
            ("OTHER_3X_LINUX", 108usize),
            ("OTHER_3X_LINUX_64", 109usize),
            ("OTHER_4X_LINUX", 110usize),
            ("OTHER_4X_LINUX_64", 111usize),
            ("OTHER_5X_LINUX", 112usize),
            ("OTHER_5X_LINUX_64", 113usize),
            ("OTHER_64", 114usize),
            ("OTHER_6X_LINUX", 115usize),
            ("OTHER_6X_LINUX_64", 116usize),
            ("OTHER_7X_LINUX", 117usize),
            ("OTHER_7X_LINUX_64", 118usize),
            ("OTHER_LINUX", 119usize),
            ("OTHER_LINUX_64", 120usize),
            ("PARDUS_64", 121usize),
            ("PROLINUX_64", 122usize),
            ("REDHAT", 123usize),
            ("RHEL_10_64", 124usize),
            ("RHEL_2", 125usize),
            ("RHEL_3", 126usize),
            ("RHEL_3_64", 127usize),
            ("RHEL_4", 128usize),
            ("RHEL_4_64", 129usize),
            ("RHEL_5", 130usize),
            ("RHEL_5_64", 131usize),
            ("RHEL_6", 132usize),
            ("RHEL_6_64", 133usize),
            ("RHEL_7", 134usize),
            ("RHEL_7_64", 135usize),
            ("RHEL_8_64", 136usize),
            ("RHEL_9_64", 137usize),
            ("ROCKYLINUX_64", 138usize),
            ("SJDS", 139usize),
            ("SLES", 140usize),
            ("SLES_10", 141usize),
            ("SLES_10_64", 142usize),
            ("SLES_11", 143usize),
            ("SLES_11_64", 144usize),
            ("SLES_12", 145usize),
            ("SLES_12_64", 146usize),
            ("SLES_15_64", 147usize),
            ("SLES_16_64", 148usize),
            ("SLES_64", 149usize),
            ("SOLARIS_10", 150usize),
            ("SOLARIS_10_64", 151usize),
            ("SOLARIS_11_64", 152usize),
            ("SOLARIS_6", 153usize),
            ("SOLARIS_7", 154usize),
            ("SOLARIS_8", 155usize),
            ("SOLARIS_9", 156usize),
            ("SUSE", 157usize),
            ("SUSE_64", 158usize),
            ("TURBO_LINUX", 159usize),
            ("TURBO_LINUX_64", 160usize),
            ("UBUNTU", 161usize),
            ("UBUNTU_64", 162usize),
            ("UNIXWARE_7", 163usize),
            ("VMKERNEL", 164usize),
            ("VMKERNEL_5", 165usize),
            ("VMKERNEL_6", 166usize),
            ("VMKERNEL_65", 167usize),
            ("VMKERNEL_7", 168usize),
            ("VMKERNEL_8", 169usize),
            ("VMKERNEL_9", 170usize),
            ("VMWARE_PHOTON_64", 171usize),
            ("WINDOWS_11_64", 172usize),
            ("WINDOWS_12_64", 173usize),
            ("WINDOWS_7", 174usize),
            ("WINDOWS_7_64", 175usize),
            ("WINDOWS_7_SERVER_64", 176usize),
            ("WINDOWS_8", 177usize),
            ("WINDOWS_8_64", 178usize),
            ("WINDOWS_8_SERVER_64", 179usize),
            ("WINDOWS_9", 180usize),
            ("WINDOWS_9_64", 181usize),
            ("WINDOWS_9_SERVER_64", 182usize),
            ("WINDOWS_HYPERV", 183usize),
            ("WINDOWS_SERVER_2019", 184usize),
            ("WINDOWS_SERVER_2021", 185usize),
            ("WINDOWS_SERVER_2025", 186usize),
            ("WIN_2000_ADV_SERV", 187usize),
            ("WIN_2000_PRO", 188usize),
            ("WIN_2000_SERV", 189usize),
            ("WIN_31", 190usize),
            ("WIN_95", 191usize),
            ("WIN_98", 192usize),
            ("WIN_LONGHORN", 193usize),
            ("WIN_LONGHORN_64", 194usize),
            ("WIN_ME", 195usize),
            ("WIN_NET_BUSINESS", 196usize),
            ("WIN_NET_DATACENTER", 197usize),
            ("WIN_NET_DATACENTER_64", 198usize),
            ("WIN_NET_ENTERPRISE", 199usize),
            ("WIN_NET_ENTERPRISE_64", 200usize),
            ("WIN_NET_STANDARD", 201usize),
            ("WIN_NET_STANDARD_64", 202usize),
            ("WIN_NET_WEB", 203usize),
            ("WIN_NT", 204usize),
            ("WIN_VISTA", 205usize),
            ("WIN_VISTA_64", 206usize),
            ("WIN_XP_HOME", 207usize),
            ("WIN_XP_PRO", 208usize),
            ("WIN_XP_PRO_64", 209usize),
        ];
        let midiserde_at = KEYS
            .partition_point(|midiserde_probe| midiserde_probe.0 < midiserde_text);
        if midiserde_at < KEYS.len() && KEYS[midiserde_at].0 == midiserde_text {
            match KEYS[midiserde_at].1 {
                0usize => GuestOs::Almalinux64,
                1usize => GuestOs::Amazonlinux264,
                2usize => GuestOs::Amazonlinux364,
                3usize => GuestOs::Asianux3,
                4usize => GuestOs::Asianux364,
                5usize => GuestOs::Asianux4,
                6usize => GuestOs::Asianux464,
                7usize => GuestOs::Asianux564,
                8usize => GuestOs::Asianux764,
                9usize => GuestOs::Asianux864,
                10usize => GuestOs::Asianux964,
                11usize => GuestOs::Centos,
                12usize => GuestOs::Centos6,
                13usize => GuestOs::Centos64,
                14usize => GuestOs::Centos664,
                15usize => GuestOs::Centos7,
                16usize => GuestOs::Centos764,
                17usize => GuestOs::Centos864,
                18usize => GuestOs::Centos964,
                19usize => GuestOs::Coreos64,
                20usize => GuestOs::Crxpod1,
                21usize => GuestOs::Crxsys1,
                22usize => GuestOs::Darwin,
                23usize => GuestOs::Darwin10,
                24usize => GuestOs::Darwin1064,
                25usize => GuestOs::Darwin11,
                26usize => GuestOs::Darwin1164,
                27usize => GuestOs::Darwin1264,
                28usize => GuestOs::Darwin1364,
                29usize => GuestOs::Darwin1464,
                30usize => GuestOs::Darwin1564,
                31usize => GuestOs::Darwin1664,
                32usize => GuestOs::Darwin1764,
                33usize => GuestOs::Darwin1864,
                34usize => GuestOs::Darwin1964,
                35usize => GuestOs::Darwin2064,
                36usize => GuestOs::Darwin2164,
                37usize => GuestOs::Darwin2264,
                38usize => GuestOs::Darwin2364,
                39usize => GuestOs::Darwin64,
                40usize => GuestOs::Debian10,
                41usize => GuestOs::Debian1064,
                42usize => GuestOs::Debian11,
                43usize => GuestOs::Debian1164,
                44usize => GuestOs::Debian12,
                45usize => GuestOs::Debian1264,
                46usize => GuestOs::Debian13,
                47usize => GuestOs::Debian1364,
                48usize => GuestOs::Debian4,
                49usize => GuestOs::Debian464,
                50usize => GuestOs::Debian5,
                51usize => GuestOs::Debian564,
                52usize => GuestOs::Debian6,
                53usize => GuestOs::Debian664,
                54usize => GuestOs::Debian7,
                55usize => GuestOs::Debian764,
                56usize => GuestOs::Debian8,
                57usize => GuestOs::Debian864,
                58usize => GuestOs::Debian9,
                59usize => GuestOs::Debian964,
                60usize => GuestOs::Dos,
                61usize => GuestOs::Ecomstation,
                62usize => GuestOs::Ecomstation2,
                63usize => GuestOs::Fedora,
                64usize => GuestOs::Fedora64,
                65usize => GuestOs::Freebsd,
                66usize => GuestOs::Freebsd11,
                67usize => GuestOs::Freebsd1164,
                68usize => GuestOs::Freebsd12,
                69usize => GuestOs::Freebsd1264,
                70usize => GuestOs::Freebsd13,
                71usize => GuestOs::Freebsd1364,
                72usize => GuestOs::Freebsd14,
                73usize => GuestOs::Freebsd1464,
                74usize => GuestOs::Freebsd15,
                75usize => GuestOs::Freebsd1564,
                76usize => GuestOs::Freebsd64,
                77usize => GuestOs::Fusionos64,
                78usize => GuestOs::GenericLinux,
                79usize => GuestOs::Kylinlinux64,
                80usize => GuestOs::Mandrake,
                81usize => GuestOs::Mandriva,
                82usize => GuestOs::Mandriva64,
                83usize => GuestOs::Miraclelinux64,
                84usize => GuestOs::Netware4,
                85usize => GuestOs::Netware5,
                86usize => GuestOs::Netware6,
                87usize => GuestOs::Nld9,
                88usize => GuestOs::Oes,
                89usize => GuestOs::Openserver5,
                90usize => GuestOs::Openserver6,
                91usize => GuestOs::Opensuse,
                92usize => GuestOs::Opensuse64,
                93usize => GuestOs::OracleLinux,
                94usize => GuestOs::OracleLinux1064,
                95usize => GuestOs::OracleLinux6,
                96usize => GuestOs::OracleLinux64,
                97usize => GuestOs::OracleLinux664,
                98usize => GuestOs::OracleLinux7,
                99usize => GuestOs::OracleLinux764,
                100usize => GuestOs::OracleLinux864,
                101usize => GuestOs::OracleLinux964,
                102usize => GuestOs::Os2,
                103usize => GuestOs::Other,
                104usize => GuestOs::Other24XLinux,
                105usize => GuestOs::Other24XLinux64,
                106usize => GuestOs::Other26XLinux,
                107usize => GuestOs::Other26XLinux64,
                108usize => GuestOs::Other3XLinux,
                109usize => GuestOs::Other3XLinux64,
                110usize => GuestOs::Other4XLinux,
                111usize => GuestOs::Other4XLinux64,
                112usize => GuestOs::Other5XLinux,
                113usize => GuestOs::Other5XLinux64,
                114usize => GuestOs::Other64,
                115usize => GuestOs::Other6XLinux,
                116usize => GuestOs::Other6XLinux64,
                117usize => GuestOs::Other7XLinux,
                118usize => GuestOs::Other7XLinux64,
                119usize => GuestOs::OtherLinux,
                120usize => GuestOs::OtherLinux64,
                121usize => GuestOs::Pardus64,
                122usize => GuestOs::Prolinux64,
                123usize => GuestOs::Redhat,
                124usize => GuestOs::Rhel1064,
                125usize => GuestOs::Rhel2,
                126usize => GuestOs::Rhel3,
                127usize => GuestOs::Rhel364,
                128usize => GuestOs::Rhel4,
                129usize => GuestOs::Rhel464,
                130usize => GuestOs::Rhel5,
                131usize => GuestOs::Rhel564,
                132usize => GuestOs::Rhel6,
                133usize => GuestOs::Rhel664,
                134usize => GuestOs::Rhel7,
                135usize => GuestOs::Rhel764,
                136usize => GuestOs::Rhel864,
                137usize => GuestOs::Rhel964,
                138usize => GuestOs::Rockylinux64,
                139usize => GuestOs::Sjds,
                140usize => GuestOs::Sles,
                141usize => GuestOs::Sles10,
                142usize => GuestOs::Sles1064,
                143usize => GuestOs::Sles11,
                144usize => GuestOs::Sles1164,
                145usize => GuestOs::Sles12,
                146usize => GuestOs::Sles1264,
                147usize => GuestOs::Sles1564,
                148usize => GuestOs::Sles1664,
                149usize => GuestOs::Sles64,
                150usize => GuestOs::Solaris10,
                151usize => GuestOs::Solaris1064,
                152usize => GuestOs::Solaris1164,
                153usize => GuestOs::Solaris6,
                154usize => GuestOs::Solaris7,
                155usize => GuestOs::Solaris8,
                156usize => GuestOs::Solaris9,
                157usize => GuestOs::Suse,
                158usize => GuestOs::Suse64,
                159usize => GuestOs::TurboLinux,
                160usize => GuestOs::TurboLinux64,
                161usize => GuestOs::Ubuntu,
                162usize => GuestOs::Ubuntu64,
                163usize => GuestOs::Unixware7,
                164usize => GuestOs::Vmkernel,
                165usize => GuestOs::Vmkernel5,
                166usize => GuestOs::Vmkernel6,
                167usize => GuestOs::Vmkernel65,
                168usize => GuestOs::Vmkernel7,
                169usize => GuestOs::Vmkernel8,
                170usize => GuestOs::Vmkernel9,
                171usize => GuestOs::VmwarePhoton64,
                172usize => GuestOs::Windows1164,
                173usize => GuestOs::Windows1264,
                174usize => GuestOs::Windows7,
                175usize => GuestOs::Windows764,
                176usize => GuestOs::Windows7Server64,
                177usize => GuestOs::Windows8,
                178usize => GuestOs::Windows864,
                179usize => GuestOs::Windows8Server64,
                180usize => GuestOs::Windows9,
                181usize => GuestOs::Windows964,
                182usize => GuestOs::Windows9Server64,
                183usize => GuestOs::WindowsHyperv,
                184usize => GuestOs::WindowsServer2019,
                185usize => GuestOs::WindowsServer2021,
                186usize => GuestOs::WindowsServer2025,
                187usize => GuestOs::Win2000AdvServ,
                188usize => GuestOs::Win2000Pro,
                189usize => GuestOs::Win2000Serv,
                190usize => GuestOs::Win31,
                191usize => GuestOs::Win95,
                192usize => GuestOs::Win98,
                193usize => GuestOs::WinLonghorn,
                194usize => GuestOs::WinLonghorn64,
                195usize => GuestOs::WinMe,
                196usize => GuestOs::WinNetBusiness,
                197usize => GuestOs::WinNetDatacenter,
                198usize => GuestOs::WinNetDatacenter64,
                199usize => GuestOs::WinNetEnterprise,
                200usize => GuestOs::WinNetEnterprise64,
                201usize => GuestOs::WinNetStandard,
                202usize => GuestOs::WinNetStandard64,
                203usize => GuestOs::WinNetWeb,
                204usize => GuestOs::WinNt,
                205usize => GuestOs::WinVista,
                206usize => GuestOs::WinVista64,
                207usize => GuestOs::WinXpHome,
                208usize => GuestOs::WinXpPro,
                209usize => GuestOs::WinXpPro64,
                _ => GuestOs::Other_(::std::borrow::ToOwned::to_owned(midiserde_text)),
            }
        } else {
            GuestOs::Other_(::std::borrow::ToOwned::to_owned(midiserde_text))
        }
    }
    impl ::midiserde::Deserialize for GuestOs {
        fn begin(
            midiserde_value: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_value)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<GuestOs> {
        fn string(
            &mut self,
            midiserde_text: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<()> {
            let midiserde_value = midiserde_classify(midiserde_text);
            self.out = ::core::option::Option::Some(midiserde_value);
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_wire(midiserde_this: &GuestOs) -> &::core::primitive::str {
        match midiserde_this {
            GuestOs::Dos => "DOS",
            GuestOs::Win31 => "WIN_31",
            GuestOs::Win95 => "WIN_95",
            GuestOs::Win98 => "WIN_98",
            GuestOs::WinMe => "WIN_ME",
            GuestOs::WinNt => "WIN_NT",
            GuestOs::Win2000Pro => "WIN_2000_PRO",
            GuestOs::Win2000Serv => "WIN_2000_SERV",
            GuestOs::Win2000AdvServ => "WIN_2000_ADV_SERV",
            GuestOs::WinXpHome => "WIN_XP_HOME",
            GuestOs::WinXpPro => "WIN_XP_PRO",
            GuestOs::WinXpPro64 => "WIN_XP_PRO_64",
            GuestOs::WinNetWeb => "WIN_NET_WEB",
            GuestOs::WinNetStandard => "WIN_NET_STANDARD",
            GuestOs::WinNetEnterprise => "WIN_NET_ENTERPRISE",
            GuestOs::WinNetDatacenter => "WIN_NET_DATACENTER",
            GuestOs::WinNetBusiness => "WIN_NET_BUSINESS",
            GuestOs::WinNetStandard64 => "WIN_NET_STANDARD_64",
            GuestOs::WinNetEnterprise64 => "WIN_NET_ENTERPRISE_64",
            GuestOs::WinLonghorn => "WIN_LONGHORN",
            GuestOs::WinLonghorn64 => "WIN_LONGHORN_64",
            GuestOs::WinNetDatacenter64 => "WIN_NET_DATACENTER_64",
            GuestOs::WinVista => "WIN_VISTA",
            GuestOs::WinVista64 => "WIN_VISTA_64",
            GuestOs::Windows7 => "WINDOWS_7",
            GuestOs::Windows764 => "WINDOWS_7_64",
            GuestOs::Windows7Server64 => "WINDOWS_7_SERVER_64",
            GuestOs::Windows8 => "WINDOWS_8",
            GuestOs::Windows864 => "WINDOWS_8_64",
            GuestOs::Windows8Server64 => "WINDOWS_8_SERVER_64",
            GuestOs::Windows9 => "WINDOWS_9",
            GuestOs::Windows964 => "WINDOWS_9_64",
            GuestOs::Windows9Server64 => "WINDOWS_9_SERVER_64",
            GuestOs::Windows1164 => "WINDOWS_11_64",
            GuestOs::Windows1264 => "WINDOWS_12_64",
            GuestOs::WindowsHyperv => "WINDOWS_HYPERV",
            GuestOs::WindowsServer2019 => "WINDOWS_SERVER_2019",
            GuestOs::WindowsServer2021 => "WINDOWS_SERVER_2021",
            GuestOs::WindowsServer2025 => "WINDOWS_SERVER_2025",
            GuestOs::Freebsd => "FREEBSD",
            GuestOs::Freebsd64 => "FREEBSD_64",
            GuestOs::Freebsd11 => "FREEBSD_11",
            GuestOs::Freebsd12 => "FREEBSD_12",
            GuestOs::Freebsd13 => "FREEBSD_13",
            GuestOs::Freebsd14 => "FREEBSD_14",
            GuestOs::Freebsd15 => "FREEBSD_15",
            GuestOs::Freebsd1164 => "FREEBSD_11_64",
            GuestOs::Freebsd1264 => "FREEBSD_12_64",
            GuestOs::Freebsd1364 => "FREEBSD_13_64",
            GuestOs::Freebsd1464 => "FREEBSD_14_64",
            GuestOs::Freebsd1564 => "FREEBSD_15_64",
            GuestOs::Redhat => "REDHAT",
            GuestOs::Rhel2 => "RHEL_2",
            GuestOs::Rhel3 => "RHEL_3",
            GuestOs::Rhel364 => "RHEL_3_64",
            GuestOs::Rhel4 => "RHEL_4",
            GuestOs::Rhel464 => "RHEL_4_64",
            GuestOs::Rhel5 => "RHEL_5",
            GuestOs::Rhel564 => "RHEL_5_64",
            GuestOs::Rhel6 => "RHEL_6",
            GuestOs::Rhel664 => "RHEL_6_64",
            GuestOs::Rhel7 => "RHEL_7",
            GuestOs::Rhel764 => "RHEL_7_64",
            GuestOs::Rhel864 => "RHEL_8_64",
            GuestOs::Rhel964 => "RHEL_9_64",
            GuestOs::Rhel1064 => "RHEL_10_64",
            GuestOs::Centos => "CENTOS",
            GuestOs::Centos64 => "CENTOS_64",
            GuestOs::Centos6 => "CENTOS_6",
            GuestOs::Centos664 => "CENTOS_6_64",
            GuestOs::Centos7 => "CENTOS_7",
            GuestOs::Centos764 => "CENTOS_7_64",
            GuestOs::Centos864 => "CENTOS_8_64",
            GuestOs::Centos964 => "CENTOS_9_64",
            GuestOs::OracleLinux => "ORACLE_LINUX",
            GuestOs::OracleLinux64 => "ORACLE_LINUX_64",
            GuestOs::OracleLinux6 => "ORACLE_LINUX_6",
            GuestOs::OracleLinux664 => "ORACLE_LINUX_6_64",
            GuestOs::OracleLinux7 => "ORACLE_LINUX_7",
            GuestOs::OracleLinux764 => "ORACLE_LINUX_7_64",
            GuestOs::OracleLinux864 => "ORACLE_LINUX_8_64",
            GuestOs::OracleLinux964 => "ORACLE_LINUX_9_64",
            GuestOs::OracleLinux1064 => "ORACLE_LINUX_10_64",
            GuestOs::Suse => "SUSE",
            GuestOs::Suse64 => "SUSE_64",
            GuestOs::Sles => "SLES",
            GuestOs::Sles64 => "SLES_64",
            GuestOs::Sles10 => "SLES_10",
            GuestOs::Sles1064 => "SLES_10_64",
            GuestOs::Sles11 => "SLES_11",
            GuestOs::Sles1164 => "SLES_11_64",
            GuestOs::Sles12 => "SLES_12",
            GuestOs::Sles1264 => "SLES_12_64",
            GuestOs::Sles1564 => "SLES_15_64",
            GuestOs::Sles1664 => "SLES_16_64",
            GuestOs::Nld9 => "NLD_9",
            GuestOs::Oes => "OES",
            GuestOs::Sjds => "SJDS",
            GuestOs::Mandrake => "MANDRAKE",
            GuestOs::Mandriva => "MANDRIVA",
            GuestOs::Mandriva64 => "MANDRIVA_64",
            GuestOs::TurboLinux => "TURBO_LINUX",
            GuestOs::TurboLinux64 => "TURBO_LINUX_64",
            GuestOs::Ubuntu => "UBUNTU",
            GuestOs::Ubuntu64 => "UBUNTU_64",
            GuestOs::Debian4 => "DEBIAN_4",
            GuestOs::Debian464 => "DEBIAN_4_64",
            GuestOs::Debian5 => "DEBIAN_5",
            GuestOs::Debian564 => "DEBIAN_5_64",
            GuestOs::Debian6 => "DEBIAN_6",
            GuestOs::Debian664 => "DEBIAN_6_64",
            GuestOs::Debian7 => "DEBIAN_7",
            GuestOs::Debian764 => "DEBIAN_7_64",
            GuestOs::Debian8 => "DEBIAN_8",
            GuestOs::Debian864 => "DEBIAN_8_64",
            GuestOs::Debian9 => "DEBIAN_9",
            GuestOs::Debian964 => "DEBIAN_9_64",
            GuestOs::Debian10 => "DEBIAN_10",
            GuestOs::Debian1064 => "DEBIAN_10_64",
            GuestOs::Debian11 => "DEBIAN_11",
            GuestOs::Debian1164 => "DEBIAN_11_64",
            GuestOs::Debian12 => "DEBIAN_12",
            GuestOs::Debian1264 => "DEBIAN_12_64",
            GuestOs::Debian13 => "DEBIAN_13",
            GuestOs::Debian1364 => "DEBIAN_13_64",
            GuestOs::Asianux3 => "ASIANUX_3",
            GuestOs::Asianux364 => "ASIANUX_3_64",
            GuestOs::Asianux4 => "ASIANUX_4",
            GuestOs::Asianux464 => "ASIANUX_4_64",
            GuestOs::Asianux564 => "ASIANUX_5_64",
            GuestOs::Asianux764 => "ASIANUX_7_64",
            GuestOs::Asianux864 => "ASIANUX_8_64",
            GuestOs::Asianux964 => "ASIANUX_9_64",
            GuestOs::Miraclelinux64 => "MIRACLELINUX_64",
            GuestOs::Pardus64 => "PARDUS_64",
            GuestOs::Opensuse => "OPENSUSE",
            GuestOs::Opensuse64 => "OPENSUSE_64",
            GuestOs::Fedora => "FEDORA",
            GuestOs::Fedora64 => "FEDORA_64",
            GuestOs::Coreos64 => "COREOS_64",
            GuestOs::VmwarePhoton64 => "VMWARE_PHOTON_64",
            GuestOs::Other24XLinux => "OTHER_24X_LINUX",
            GuestOs::Other24XLinux64 => "OTHER_24X_LINUX_64",
            GuestOs::Other26XLinux => "OTHER_26X_LINUX",
            GuestOs::Other26XLinux64 => "OTHER_26X_LINUX_64",
            GuestOs::Other3XLinux => "OTHER_3X_LINUX",
            GuestOs::Other3XLinux64 => "OTHER_3X_LINUX_64",
            GuestOs::Other4XLinux => "OTHER_4X_LINUX",
            GuestOs::Other4XLinux64 => "OTHER_4X_LINUX_64",
            GuestOs::Other5XLinux => "OTHER_5X_LINUX",
            GuestOs::Other5XLinux64 => "OTHER_5X_LINUX_64",
            GuestOs::Other6XLinux => "OTHER_6X_LINUX",
            GuestOs::Other6XLinux64 => "OTHER_6X_LINUX_64",
            GuestOs::Other7XLinux => "OTHER_7X_LINUX",
            GuestOs::Other7XLinux64 => "OTHER_7X_LINUX_64",
            GuestOs::OtherLinux => "OTHER_LINUX",
            GuestOs::GenericLinux => "GENERIC_LINUX",
            GuestOs::OtherLinux64 => "OTHER_LINUX_64",
            GuestOs::Solaris6 => "SOLARIS_6",
            GuestOs::Solaris7 => "SOLARIS_7",
            GuestOs::Solaris8 => "SOLARIS_8",
            GuestOs::Solaris9 => "SOLARIS_9",
            GuestOs::Solaris10 => "SOLARIS_10",
            GuestOs::Solaris1064 => "SOLARIS_10_64",
            GuestOs::Solaris1164 => "SOLARIS_11_64",
            GuestOs::Fusionos64 => "FUSIONOS_64",
            GuestOs::Prolinux64 => "PROLINUX_64",
            GuestOs::Kylinlinux64 => "KYLINLINUX_64",
            GuestOs::Os2 => "OS2",
            GuestOs::Ecomstation => "ECOMSTATION",
            GuestOs::Ecomstation2 => "ECOMSTATION_2",
            GuestOs::Netware4 => "NETWARE_4",
            GuestOs::Netware5 => "NETWARE_5",
            GuestOs::Netware6 => "NETWARE_6",
            GuestOs::Openserver5 => "OPENSERVER_5",
            GuestOs::Openserver6 => "OPENSERVER_6",
            GuestOs::Unixware7 => "UNIXWARE_7",
            GuestOs::Darwin => "DARWIN",
            GuestOs::Darwin64 => "DARWIN_64",
            GuestOs::Darwin10 => "DARWIN_10",
            GuestOs::Darwin1064 => "DARWIN_10_64",
            GuestOs::Darwin11 => "DARWIN_11",
            GuestOs::Darwin1164 => "DARWIN_11_64",
            GuestOs::Darwin1264 => "DARWIN_12_64",
            GuestOs::Darwin1364 => "DARWIN_13_64",
            GuestOs::Darwin1464 => "DARWIN_14_64",
            GuestOs::Darwin1564 => "DARWIN_15_64",
            GuestOs::Darwin1664 => "DARWIN_16_64",
            GuestOs::Darwin1764 => "DARWIN_17_64",
            GuestOs::Darwin1864 => "DARWIN_18_64",
            GuestOs::Darwin1964 => "DARWIN_19_64",
            GuestOs::Darwin2064 => "DARWIN_20_64",
            GuestOs::Darwin2164 => "DARWIN_21_64",
            GuestOs::Darwin2264 => "DARWIN_22_64",
            GuestOs::Darwin2364 => "DARWIN_23_64",
            GuestOs::Vmkernel => "VMKERNEL",
            GuestOs::Vmkernel5 => "VMKERNEL_5",
            GuestOs::Vmkernel6 => "VMKERNEL_6",
            GuestOs::Vmkernel65 => "VMKERNEL_65",
            GuestOs::Vmkernel7 => "VMKERNEL_7",
            GuestOs::Vmkernel8 => "VMKERNEL_8",
            GuestOs::Vmkernel9 => "VMKERNEL_9",
            GuestOs::Amazonlinux264 => "AMAZONLINUX2_64",
            GuestOs::Amazonlinux364 => "AMAZONLINUX3_64",
            GuestOs::Crxpod1 => "CRXPOD_1",
            GuestOs::Crxsys1 => "CRXSYS_1",
            GuestOs::Rockylinux64 => "ROCKYLINUX_64",
            GuestOs::Almalinux64 => "ALMALINUX_64",
            GuestOs::Other => "OTHER",
            GuestOs::Other64 => "OTHER_64",
            GuestOs::Other_(midiserde_payload) => midiserde_payload,
        }
    }
    impl ::midiserde::Serialize for GuestOs {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Str(
                ::std::borrow::Cow::Borrowed(midiserde_wire(self)),
            )
        }
    }
};

/// The Vcenter.Vm.GuestOSFamily enumerated type defines the valid guest operating system family types reported by a virtual machine.
///
/// Possible values:
///   - `WINDOWS`: Windows operating system
///   - `LINUX`: Linux operating system
///   - `NETWARE`: Novell Netware
///   - `SOLARIS`: Solaris operating system
///   - `DARWIN`: Mac OS operating system
///   - `OTHER`: Other operating systems
///
///
/// This enumeration was added in __vSphere API 6.7__.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum GuestOsFamily {
    /// Windows operating system
    Windows,
    /// Linux operating system
    Linux,
    /// Novell Netware
    Netware,
    /// Solaris operating system
    Solaris,
    /// Mac OS operating system
    Darwin,
    /// Other operating systems
    Other,
    /// Enumeration value not known at compile time.
    Other_(String),
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown: string_variant
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    fn midiserde_classify(midiserde_text: &::core::primitive::str) -> GuestOsFamily {
        match midiserde_text {
            "WINDOWS" => GuestOsFamily::Windows,
            "LINUX" => GuestOsFamily::Linux,
            "NETWARE" => GuestOsFamily::Netware,
            "SOLARIS" => GuestOsFamily::Solaris,
            "DARWIN" => GuestOsFamily::Darwin,
            "OTHER" => GuestOsFamily::Other,
            _ => GuestOsFamily::Other_(::std::borrow::ToOwned::to_owned(midiserde_text)),
        }
    }
    impl ::midiserde::Deserialize for GuestOsFamily {
        fn begin(
            midiserde_value: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_value)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<GuestOsFamily> {
        fn string(
            &mut self,
            midiserde_text: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<()> {
            let midiserde_value = midiserde_classify(midiserde_text);
            self.out = ::core::option::Option::Some(midiserde_value);
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_wire(midiserde_this: &GuestOsFamily) -> &::core::primitive::str {
        match midiserde_this {
            GuestOsFamily::Windows => "WINDOWS",
            GuestOsFamily::Linux => "LINUX",
            GuestOsFamily::Netware => "NETWARE",
            GuestOsFamily::Solaris => "SOLARIS",
            GuestOsFamily::Darwin => "DARWIN",
            GuestOsFamily::Other => "OTHER",
            GuestOsFamily::Other_(midiserde_payload) => midiserde_payload,
        }
    }
    impl ::midiserde::Serialize for GuestOsFamily {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Str(
                ::std::borrow::Cow::Borrowed(midiserde_wire(self)),
            )
        }
    }
};

