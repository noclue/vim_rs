// Auto-generated data structures

/// The Vcenter.Vm.Guest.Identity.Info schema contains information describing the guest operating system identification.
///
/// This schema was added in __vSphere API 6.7__.
#[derive(Debug)]
pub struct Info {
    /// Guest operating system identifier (short name).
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
    ///
    ///
    /// For more information see: *Vcenter.Vm.GuestOS*.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub name: crate::api::vcenter::vm::GuestOs,
    /// Guest operating system family.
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
    /// For more information see: *Vcenter.Vm.GuestOSFamily*.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub family: crate::api::vcenter::vm::GuestOsFamily,
    /// Guest operating system full name.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub full_name: crate::api::vapi::std::LocalizableMessage,
    /// Hostname of the guest operating system.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub host_name: String,
    /// IP address assigned by the guest operating system.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` the guest does not have an IP address.
    pub ip_address: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Info {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Info> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    name: ::core::option::Option::None,
                    family: ::core::option::Option::None,
                    full_name: ::core::option::Option::None,
                    host_name: ::core::option::Option::None,
                    ip_address: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Info>,
        name: ::core::option::Option<crate::api::vcenter::vm::GuestOs>,
        family: ::core::option::Option<crate::api::vcenter::vm::GuestOsFamily>,
        full_name: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        host_name: ::core::option::Option<String>,
        ip_address: ::core::option::Option<::core::option::Option<String>>,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "name" if self.name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.name),
                    )
                }
                "name" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "family" if self.family.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.family),
                    )
                }
                "family" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "full_name" if self.full_name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.full_name),
                    )
                }
                "full_name" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "host_name" if self.host_name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.host_name),
                    )
                }
                "host_name" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "ip_address" if self.ip_address.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.ip_address),
                    )
                }
                "ip_address" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(Info {
                name: self.name.take().ok_or(::midiserde::protocol::Error)?,
                family: self.family.take().ok_or(::midiserde::protocol::Error)?,
                full_name: self.full_name.take().ok_or(::midiserde::protocol::Error)?,
                host_name: self.host_name.take().ok_or(::midiserde::protocol::Error)?,
                ip_address: self.ip_address.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "family",
            "full_name",
            "host_name",
            "ip_address",
            "name",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Info,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => true,
                2usize => true,
                3usize => true,
                4usize => self.midiserde_data.ip_address.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("name"),
                        &self.midiserde_data.name,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("family"),
                        &self.midiserde_data.family,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("full_name"),
                        &self.midiserde_data.full_name,
                    ))
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("host_name"),
                        &self.midiserde_data.host_name,
                    ))
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .ip_address
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("ip_address"),
                            midiserde_value5,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 5usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for Info {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl Info {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        name: crate::api::vcenter::vm::GuestOs,
        family: crate::api::vcenter::vm::GuestOsFamily,
        full_name: crate::api::vapi::std::LocalizableMessage,
        host_name: impl Into<String>,
    ) -> Self {
        Self {
            name,
            family,
            full_name,
            host_name: host_name.into(),
            ip_address: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

