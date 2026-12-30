@echo off
rem Quita la extension de shell de Reinschrift A.F.
"%~dp0reinschrift-gui.exe" --uninstall-intercept
if errorlevel 1 (echo No se pudo quitar.) else (echo Interceptacion eliminada. Reinicia el Explorador o cierra sesion para liberar la DLL.)
pause
