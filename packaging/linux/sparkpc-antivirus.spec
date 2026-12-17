Name:           sparkpc-antivirus
Version:        @VERSION@
Release:        1
Summary:        Native antivirus suite for the desktop
License:        MIT
URL:            https://github.com/scorpionlegend/sparkpc-antivirus
BuildArch:      x86_64
AutoReqProv:    no

%description
SparkPC Antivirus is a native antivirus suite written in Rust with egui:
scans, shields, firewall, privacy tools and performance cleanup in one app.
The scanner is simulated and does not detect real malware.

%install
mkdir -p %{buildroot}/usr/bin
mkdir -p %{buildroot}/usr/share/applications
mkdir -p %{buildroot}/usr/share/icons/hicolor/256x256/apps
install -m 755 %{_sourcedir}/sparkpc-antivirus %{buildroot}/usr/bin/sparkpc-antivirus
install -m 644 %{_sourcedir}/sparkpc-antivirus.desktop %{buildroot}/usr/share/applications/sparkpc-antivirus.desktop
install -m 644 %{_sourcedir}/sparkpc-antivirus.png %{buildroot}/usr/share/icons/hicolor/256x256/apps/sparkpc-antivirus.png

%files
/usr/bin/sparkpc-antivirus
/usr/share/applications/sparkpc-antivirus.desktop
/usr/share/icons/hicolor/256x256/apps/sparkpc-antivirus.png
