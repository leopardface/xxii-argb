Unicode true
Icon "assets\xxii.ico"
UninstallIcon "assets\xxii.ico"
Name "XXII ARGB Studio 0.14.1 beta 1"
OutFile "XXII-ARGB-v0.14.1-beta.1-Setup.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\XXII-ARGB"
SetCompressor /SOLID lzma
ShowInstDetails show
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles
Section "Studio"
 SetOutPath "$INSTDIR"
 File "XXII-ARGB.exe"
 File "WebView2Loader.dll"
 File "iCUESDK.x64_2019.dll"
 File "com.xxii.argb.streamDeckPlugin"
 File "README.txt"
 File "CREATIVE.txt"
 SetOutPath "$INSTDIR\SDK"
 File "SDK\Connections.txt"
 SetOutPath "$INSTDIR"
 SetOutPath "$INSTDIR\Integrations"
 File /r "Integrations\*.*"
 SetOutPath "$INSTDIR"
 File "DEVICE-EDITOR.txt"
 File "ROADMAP.md"
 File "NOTICES.txt"
 File "Preview.cmd"
 File "Classic.cmd"
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 CreateDirectory "$SMPROGRAMS\XXII ARGB Studio"
 CreateShortcut "$SMPROGRAMS\XXII ARGB Studio\XXII ARGB Studio.lnk" "$INSTDIR\XXII-ARGB.exe" "" "$INSTDIR\XXII-ARGB.exe" 0
 CreateShortcut "$SMPROGRAMS\XXII ARGB Studio\Offline Preview.lnk" "$INSTDIR\XXII-ARGB.exe" "--preview" "$INSTDIR\XXII-ARGB.exe" 0
 CreateShortcut "$SMPROGRAMS\XXII ARGB Studio\Stream Deck Plugin.lnk" "$INSTDIR\com.xxii.argb.streamDeckPlugin" "" "$INSTDIR\XXII-ARGB.exe" 0
 CreateShortcut "$SMPROGRAMS\XXII ARGB Studio\Getting Started.lnk" "$INSTDIR\README.txt" "" "$INSTDIR\XXII-ARGB.exe" 0
 CreateShortcut "$DESKTOP\XXII ARGB Studio.lnk" "$INSTDIR\XXII-ARGB.exe" "" "$INSTDIR\XXII-ARGB.exe" 0
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\XXII-ARGB" "DisplayName" "XXII ARGB Studio"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\XXII-ARGB" "DisplayVersion" "0.14.1-beta.1"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\XXII-ARGB" "DisplayIcon" "$INSTDIR\XXII-ARGB.exe"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\XXII-ARGB" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd
Section "Uninstall"
 ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "XXIIARGB"
 StrCmp $0 '"$INSTDIR\XXII-ARGB.exe"' 0 +2
 DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "XXIIARGB"
 DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\XXII-ARGB"
 Delete "$SMPROGRAMS\XXII ARGB Studio\XXII ARGB Studio.lnk"
 Delete "$SMPROGRAMS\XXII ARGB Studio\Offline Preview.lnk"
 Delete "$SMPROGRAMS\XXII ARGB Studio\Stream Deck Plugin.lnk"
 Delete "$SMPROGRAMS\XXII ARGB Studio\Getting Started.lnk"
 RMDir "$SMPROGRAMS\XXII ARGB Studio"
 Delete "$DESKTOP\XXII ARGB Studio.lnk"
 Delete "$INSTDIR\XXII-ARGB.exe"
 Delete "$INSTDIR\WebView2Loader.dll"
 Delete "$INSTDIR\iCUESDK.x64_2019.dll"
 Delete "$INSTDIR\com.xxii.argb.streamDeckPlugin"
 Delete "$INSTDIR\CREATIVE.txt"
 Delete "$INSTDIR\SDK\Connections.txt"
 RMDir "$INSTDIR\SDK"
 Delete "$INSTDIR\Integrations\xxii_obs.py"
 Delete "$INSTDIR\Integrations\DiscordStatus.ps1"
 Delete "$INSTDIR\Integrations\LocalEvents.ps1"
 Delete "$INSTDIR\Integrations\xxii_lights\fxmanifest.lua"
 Delete "$INSTDIR\Integrations\xxii_lights\client.lua"
 Delete "$INSTDIR\Integrations\xxii_lights\lights.html"
 RMDir "$INSTDIR\Integrations\xxii_lights"
 RMDir "$INSTDIR\Integrations"
 Delete "$INSTDIR\README.txt"
 Delete "$INSTDIR\DEVICE-EDITOR.txt"
 Delete "$INSTDIR\NOTICES.txt"
 Delete "$INSTDIR\ROADMAP.md"
 Delete "$INSTDIR\Preview.cmd"
 Delete "$INSTDIR\Classic.cmd"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir "$INSTDIR"
SectionEnd
