from pathlib import Path
import subprocess, json, concurrent.futures, time
root=Path.cwd();out=root/'target/cli-callable-admission-20261202/libraries'
out.mkdir(parents=True, exist_ok=True)
core=root/'target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll'
base=root/'target/cli-nested-foundation-final-20261126'
projects=[]
for name,deps in {
 'Neo.Configuration':['Neo.Configuration.Abstractions','Neo.DependencyInjection.Abstractions'],
 'Neo.DependencyInjection':['Neo.DependencyInjection.Abstractions'],
 'Neo.Logging':['Neo.Logging.Abstractions','Neo.DependencyInjection.Abstractions'],
 'Neo.Options':['Neo.Options.Abstractions','Neo.DependencyInjection.Abstractions'],
}.items():
 p=out/name/(name+'.rvnproj');p.parent.mkdir(exist_ok=True)
 refs='\n'.join(f'<Reference Include="{d}"><HintPath>{base/d/"bin/neoclr"/(d+".dll")}</HintPath></Reference>' for d in deps)
 p.write_text(f'''<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup>
<TargetFramework>net10.0</TargetFramework><OutputType>Library</OutputType><AssemblyName>{name}</AssemblyName><EnableDefaultCompileItems>false</EnableDefaultCompileItems>
<RavenTargetPlatform>NeoCLR</RavenTargetPlatform><RavenMetadataFormat>NeoCLR</RavenMetadataFormat><RavenNeoClrOutputFormat>ExtendedCli</RavenNeoClrOutputFormat>
<RavenNeoClrNativeCoreReference>{core}</RavenNeoClrNativeCoreReference>
<RavenNeoClrRuntimeContracts>{root}/runtime/System.Runtime/src/System.Runtime/ownership.json</RavenNeoClrRuntimeContracts><RavenNeoClrAsyncLibrary>System.Runtime</RavenNeoClrAsyncLibrary>
</PropertyGroup><ItemGroup><Compile Include="{root}/extensions/{name}/src/{name}/Neo/**/*.rvn" />{refs}</ItemGroup></Project>''')
 projects.append(p)
def run(p):
 command=['/Users/robert/.dotnet/dotnet',str(root.parent/'Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll'),'neoclr','--project',str(p)]
 start=time.monotonic();result=subprocess.run(command,capture_output=True,text=True)
 (out/(p.stem+'.txt')).write_text(result.stdout+result.stderr)
 item=dict(project=str(p),command=command,exitCode=result.returncode,seconds=round(time.monotonic()-start,2))
 print(json.dumps(item),flush=True);return item
with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool: results=list(pool.map(run,projects))
(out/'results.json').write_text(json.dumps(results,indent=2)+'\n')
