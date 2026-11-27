from pathlib import Path
import subprocess,json,os
root=Path.cwd();out=root/'target/cli-external-base-audit-20261127'
(out/'Base.rvn').write_text('''module ExternalBase

public open class Base {
    private var value: int
    init(value: int) { self.value = value }
    func Read() -> int => value
}
''')
(out/'Consumer.rvn').write_text('''module ExternalBaseConsumer

class Derived : ExternalBase.Base {
    init() : base(40) { }
    func Answer() -> int => Read() + 2
}

public func Main() -> int => Derived().Answer()
''')
results=[]
for fmt in ('Native','ExtendedCli'):
    dest=out/fmt;dest.mkdir(exist_ok=True)
    core=root/('runtime/System.Runtime/src/System.Runtime/bin/neoclr/System.Runtime.dll' if fmt=='Native' else 'target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll')
    for name,source in (('ExternalBase','Base'),('ExternalBaseConsumer','Consumer')):
        refs='' if source=='Base' else f'<Reference Include="ExternalBase"><HintPath>{dest}/bin/neoclr/ExternalBase.dll</HintPath></Reference>'
        project=dest/(name+'.rvnproj')
        project.write_text(f'''<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><TargetFramework>net10.0</TargetFramework><OutputType>{'Library' if source=='Base' else 'Exe'}</OutputType><AssemblyName>{name}</AssemblyName><EnableDefaultCompileItems>false</EnableDefaultCompileItems><RavenTargetPlatform>NeoCLR</RavenTargetPlatform><RavenMetadataFormat>NeoCLR</RavenMetadataFormat><RavenNeoClrOutputFormat>{fmt}</RavenNeoClrOutputFormat><RavenNeoClrNativeCoreReference>{core}</RavenNeoClrNativeCoreReference><RavenNeoClrRuntimeContracts>{root}/runtime/System.Runtime/src/System.Runtime/ownership.json</RavenNeoClrRuntimeContracts><RavenNeoClrAsyncLibrary>System.Runtime</RavenNeoClrAsyncLibrary></PropertyGroup><ItemGroup><Compile Include="{out}/{source}.rvn" />{refs}</ItemGroup></Project>''')
        cmd=['/Users/robert/.dotnet/dotnet',str(root.parent/'Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll'),'neoclr','--project',str(project)]
        result=subprocess.run(cmd,capture_output=True,text=True,env=dict(os.environ,DOTNET_ROOT='/Users/robert/.dotnet'))
        (dest/(name+'.log')).write_text(result.stdout+result.stderr)
        results.append(dict(format=fmt,name=name,command=cmd,exitCode=result.returncode))
        print(fmt,name,result.returncode,(result.stdout+result.stderr)[-2000:],flush=True)
        if result.returncode:break
(out/'results.json').write_text(json.dumps(results,indent=2)+'\n')
