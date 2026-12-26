@echo off
set "R=%~dp0"
cd /d "%R%"
start "" "%R%lib\ModernGekko\build-release\moderngekko-run.exe" --game "%R%extracted\SHSM" --module "%R%build\modules\R5WEA4\gR5WEA4_recomp.dll" --user-dir "%R%user" --graphics Vulkan
