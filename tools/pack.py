"""Run after cargo build --release --locked --workspace. Does not install."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,shutil,subprocess,argparse
parser=argparse.ArgumentParser()
parser.add_argument("--iscc",help="Inno Setup 6.7 compiler path")
args=parser.parse_args()
root=Path(__file__).resolve().parent.parent
dist=root/'dist'
name='GlassReader-0.2.1-windows-x64'
folder=dist/name
folder.mkdir(parents=True,exist_ok=True)

def copy(src,dest):
    dest.parent.mkdir(exist_ok=True,parents=True)
    shutil.copyfile(src,dest)
    assert dest.read_bytes()==src.read_bytes()
    return dest
def tree(base):
    return sorted(p for p in base.rglob('*') if p.is_file())
def bundle(stem,base,files):
    zip_path=dist/(stem+'.zip')
    with ZipFile(zip_path,'w',ZIP_DEFLATED,compresslevel=9) as z:
        for p in files:
            z.write(p,Path(stem)/p.relative_to(base))
    with ZipFile(zip_path) as z:
        assert z.testzip() is None
        for p in files:
            assert z.read((Path(stem)/p.relative_to(base)).as_posix())==p.read_bytes()
    print(zip_path,len(files),zip_path.stat().st_size)
    return zip_path

files=[copy(root/'target/release'/n,folder/n) for n in ['GlassReader.exe','reader_thumbnail.dll']]
decoder = root/'vendor/reader_pdfium.dll'
assert hashlib.sha256(decoder.read_bytes()).hexdigest()=='42d87f68957d745ce9377dfb1d8d63691e19082a7ec29ff421d22779d3142b29'
files.append(copy(decoder, folder/decoder.name))
# Keep the portable guide usable offline without the GitHub image directory.
files.append(copy(root/'docs/guide.zh-CN.md',folder/'README.md'))
for n in ['Register.cmd','Unregister.cmd']:
    files.append(copy(root/n,folder/n))
for p in tree(root/'notices'):
    files.append(copy(p,folder/p.relative_to(root)))
app=bundle(name,folder,files)
src=[root/n for n in ['Cargo.toml','Cargo.lock','README.md','build.rs','Register.cmd','Unregister.cmd','.gitignore']]
for n in ['src','ui','engine','epub-core','thumbnail','notices','tools','assets','books','docs','installer','vendor']:
    src+=tree(root/n)
source=bundle('GlassReader-0.2.1-source',root,src)
artifacts = [app,source,*files[:3]]
if args.iscc:
    subprocess.run([args.iscc,root/'installer/GlassReader.iss'],check=True)
    artifacts.append(dist/'GlassReader-0.2.1-Setup-x64.exe')
(dist/'SHA256SUMS.txt').write_text(''.join(hashlib.sha256(p.read_bytes()).hexdigest()+'  '+p.relative_to(dist).as_posix()+'\n' for p in artifacts),encoding='utf-8')

