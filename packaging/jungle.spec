# PyInstaller spec for Jungle Dou Shou Qi
# Build with: pyinstaller packaging/jungle.spec --noconfirm
# On Windows, output is dist/Jungle.exe -> release/Jungle.exe
# On Linux, output is dist/Jungle (ELF) - for smoke testing only, Windows exe must be built on Windows/windows-latest

import sys
from pathlib import Path

block_cipher = None

SPEC_DIR = Path(SPECPATH)
ROOT = SPEC_DIR.parent

# Collect datas: assets, docs - absolute paths for reliability
added_files = [
    (str(ROOT / 'assets'), 'assets'),
    (str(ROOT / 'docs' / 'RULES.md'), 'docs'),
]

# Icon path
icon_path = str(ROOT / 'assets' / 'icon' / 'app.ico')
if not Path(icon_path).exists():
    icon_path = None

a = Analysis(
    [str(ROOT / 'jungle' / '__main__.py')],
    pathex=[str(ROOT)],
    binaries=[],
    datas=added_files,
    hiddenimports=['PySide6.QtCore','PySide6.QtGui','PySide6.QtWidgets'],
    hookspath=[],
    hooksconfig={},
    runtime_hooks=[],
    excludes=[],
    win_no_prefer_redirects=False,
    win_private_assemblies=False,
    cipher=block_cipher,
    noarchive=False,
)

# Remove duplicate datas handling for assets
pyz = PYZ(a.pure, a.zipped_data, cipher=block_cipher)

exe = EXE(
    pyz,
    a.scripts,
    a.binaries,
    a.zipfiles,
    a.datas,
    [],
    name='Jungle',
    debug=False,
    bootloader_ignore_signals=False,
    strip=False,
    upx=False,
    upx_exclude=[],
    runtime_tmpdir=None,
    console=False,  # windowed
    disable_windowed_traceback=False,
    argv_emulation=False,
    target_arch=None,
    codesign_identity=None,
    entitlements_file=None,
    icon=icon_path,
)

# For onedir fallback, use COLLECT; for onefile we just have EXE above.
# To produce onedir, uncomment below and comment EXE's binaries inclusion?
# coll = COLLECT(exe, a.binaries, a.zipfiles, a.datas, strip=False, upx=False, upx_exclude=[], name='Jungle')
