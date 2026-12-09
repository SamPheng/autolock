#[cfg(windows)]
fn main() {
    let icon_path = std::path::Path::new("src/icon.ico");
    if !icon_path.exists() {
        panic!("Icon file 'src/icon.ico' not found!");
    }

    let mut res = winres::WindowsResource::new();
    res.set_icon("src/icon.ico");
    res.set_manifest(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>"#,
    );
    res.set("ProductName", "Auto Lock");
    res.set("FileDescription", "Auto Lock Application");
    res.set("CompanyName", "Auto Lock");
    res.compile().expect("Failed to compile Windows resources");
}

#[cfg(not(windows))]
fn main() {
    // 非Windows平台不执行任何操作
}
