"""Pack editors/vscode into dist/l68kn-<version>.vsix without any other tool."""
import json, os, zipfile
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
src = "editors/vscode"
p = json.load(open(f"{src}/package.json", encoding="utf8"))
manifest = f'''<?xml version="1.0" encoding="utf-8"?>
<PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011">
<Metadata><Identity Language="en-US" Id="{p["name"]}" Version="{p["version"]}" Publisher="{p["publisher"]}"/>
<DisplayName>{p["displayName"]}</DisplayName><Description xml:space="preserve">{p["description"]}</Description>
<Categories>{",".join(p["categories"])}</Categories>
<Properties><Property Id="Microsoft.VisualStudio.Code.Engine" Value="{p["engines"]["vscode"]}"/></Properties></Metadata>
<Installation><InstallationTarget Id="Microsoft.VisualStudio.Code"/></Installation><Dependencies/>
<Assets><Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true"/>
<Asset Type="Microsoft.VisualStudio.Services.Content.Details" Path="extension/README.md" Addressable="true"/></Assets>
</PackageManifest>'''
types = '''<?xml version="1.0" encoding="utf-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension=".json" ContentType="application/json"/><Default Extension=".js" ContentType="application/javascript"/>
<Default Extension=".md" ContentType="text/markdown"/><Default Extension=".vsixmanifest" ContentType="text/xml"/></Types>'''
out = f"dist/{p['name']}-{p['version']}.vsix"
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
    z.writestr("[Content_Types].xml", types)
    z.writestr("extension.vsixmanifest", manifest)
    for d, _, fs in os.walk(src):
        for f in fs:
            q = os.path.join(d, f)
            z.write(q, "extension/" + os.path.relpath(q, src).replace("\\", "/"))
print(out)
