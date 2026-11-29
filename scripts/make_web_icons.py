"""Génère les icônes de la version web (icon-192.png, icon-512.png) avec le dessin de l'icône Android."""
import importlib.util
import pathlib

root = pathlib.Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("make_icon", root / "android" / "make_icon.py")
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)
for px in (192, 512):
    mod.legacy(px).save(root / "web" / f"icon-{px}.png")
    print(f"web/icon-{px}.png")
