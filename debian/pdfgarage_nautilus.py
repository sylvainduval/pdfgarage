#!/usr/bin/env python3
import gettext
import subprocess
from urllib.parse import unquote, urlparse

from gi.repository import Nautilus, GObject

gettext.bindtextdomain("pdfgarage", "/usr/share/locale")
gettext.textdomain("pdfgarage")
_ = gettext.gettext


class PdfGarageMenuProvider(GObject.GObject, Nautilus.MenuProvider):
    def get_file_items(self, files):
        if len(files) != 1 or not files[0].is_directory():
            return []
        return self._build_menu(files[0])

    def get_background_items(self, current_folder):
        return self._build_menu(current_folder)

    def _build_menu(self, folder):
        top = Nautilus.MenuItem(
            name="PdfGarageMenuProvider::top",
            label="PDF Garage",
            tip="",
        )
        submenu = Nautilus.Menu()
        top.set_submenu(submenu)

        merge_item = Nautilus.MenuItem(
            name="PdfGarageMenuProvider::merge",
            label=_("Merge into single PDF file"),
            tip=_("Merge all PDFs in this folder"),
        )
        merge_item.connect("activate", self.merge, folder)
        submenu.append_item(merge_item)

        return [top]

    def merge(self, menu, folder):
        path = unquote(urlparse(folder.get_uri()).path)
        subprocess.Popen(["/usr/bin/pdfgarage-merge-gui.sh", path])