@echo off
rem Añade "Copiar/Cortar/Pegar con Reinschrift A.F." al menu contextual del Explorador (solo usuario actual)
"%~dp0reinschrift-gui.exe" --install-shell
if errorlevel 1 (echo No se pudo instalar.) else (echo Menu contextual instalado.)
pause
