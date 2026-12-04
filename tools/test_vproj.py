"""Run with python tools/test_vproj.py."""
import tempfile
import unittest
from pathlib import Path
import zipfile
import vproj

class PackageTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.project = self.root/'project'; self.project.mkdir()
        (self.project/'project.toml').write_text('id="demo"\nname="Demo"\nentry_scene="scene.toml"\n')
        (self.project/'scene.toml').write_text('id="scene"\n')
        (self.project/'code.lua').write_bytes(b'return 1\n')
        self.package = self.root/'demo.vproj'
        vproj.pack(self.project, self.package)
    def tearDown(self): self.temp.cleanup()
    def test_roundtrip(self):
        dest = self.root/'out'; m = vproj.verify(self.package, dest)
        self.assertEqual(m['entry']['type'], 'scene')
        for p in self.project.iterdir(): self.assertEqual(p.read_bytes(), (dest/p.name).read_bytes())
    def test_campaign(self):
        (self.project/'campaign.toml').write_text('title="Demo"')
        p = self.root/'campaign.vproj'; vproj.pack(self.project,p)
        self.assertEqual(vproj.verify(p)['entry']['type'],'campaign')
    def test_existing_destination(self):
        with self.assertRaises(FileExistsError): vproj.verify(self.package,self.project)
        self.assertTrue((self.project/'code.lua').exists())
    def test_existing_package(self):
        before = self.package.read_bytes()
        with self.assertRaises(FileExistsError): vproj.pack(self.project,self.package)
        self.assertEqual(before,self.package.read_bytes())
    def test_paths(self):
        for paths in [['../evil'],['C:/evil'],['CON.txt'],['a/b','A/c'],['a','a/b'],['a','a'],['a\\b']]:
            with self.subTest(paths=paths), self.assertRaises(ValueError): vproj.unique_paths(paths)
    def test_tamper(self):
        p = self.root/'bad.vproj'
        with zipfile.ZipFile(self.package) as src, zipfile.ZipFile(p,'w') as out:
            for name in src.namelist(): out.writestr(name,b'return 2\n' if name=='code.lua' else src.read(name))
        dest = self.root/'badout'
        with self.assertRaisesRegex(ValueError,'Checksum mismatch'): vproj.verify(p,dest)
        self.assertFalse(dest.exists())
    def test_extra_file(self):
        with zipfile.ZipFile(self.package,'a') as z: z.writestr('extra.lua','return 2')
        with self.assertRaises(ValueError): vproj.verify(self.package)
    def test_traversal(self):
        with zipfile.ZipFile(self.package,'a') as z: z.writestr('../outside','bad')
        with self.assertRaises(ValueError): vproj.verify(self.package,self.root/'out')
        self.assertFalse((self.root/'outside').exists())
if __name__ == '__main__': unittest.main()
