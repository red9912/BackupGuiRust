@ECHO OFF
cd %~dp0
main_emergency-backup.exe --uninstall
IF %errorlevel%==0 (
    ECHO Disabled correctly.
) ELSE (
    ECHO Error. Could not disable.
)
timeout /t 5
