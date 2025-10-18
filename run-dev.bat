@echo off
echo Setting up C++ Build Tools...
echo.
echo This will install the required C++ Desktop Development workload for Visual Studio 2022.
echo Please wait, this may take several minutes...
echo.

winget install --id Microsoft.VisualStudio.2022.BuildTools --override "--quiet --add Microsoft.VisualStudio.Workload.VCTools;includeRecommended --add Microsoft.VisualStudio.Component.VC.Tools.x86.x64 --add Microsoft.VisualStudio.Component.Windows11SDK.22000"

echo.
echo C++ Build Tools installation complete!
echo Now cleaning previous build...
cd src-tauri
cargo clean
cd ..

echo.
echo Starting Tauri development server...
npm run tauri dev
