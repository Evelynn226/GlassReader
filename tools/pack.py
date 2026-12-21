"""Run after cargo build --release --locked --workspace. Does not install."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,shutil
root=Path(__file__).resolve().parent.parent
dist=root/'dist'
name='GlassReader-0.2.0-windows-x64'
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
# Keep the portable guide usable offline without the GitHub image directory.
files.append(copy(root/'docs/guide.zh-CN.md',folder/'README.md'))
for n in ['Register.cmd','Unregister.cmd']:
    files.append(copy(root/n,folder/n))
for p in tree(root/'notices'):
    files.append(copy(p,folder/p.relative_to(root)))
app=bundle(name,folder,files)
src=[root/n for n in ['Cargo.toml','Cargo.lock','README.md','build.rs','Register.cmd','Unregister.cmd','.gitignore']]
for n in ['src','ui','engine','epub-core','thumbnail','notices','tools','assets','books','docs']:
    src+=tree(root/n)
source=bundle('GlassReader-0.2.0-source',root,src)
(dist/'SHA256SUMS.txt').write_text(''.join(hashlib.sha256(p.read_bytes()).hexdigest()+'  '+p.relative_to(dist).as_posix()+'\n' for p in [app,source,*files[:2]]),encoding='utf-8')

