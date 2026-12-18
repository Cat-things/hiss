using UnrealBuildTool;
using System.IO;

public class Hiss : ModuleRules
{
    public Hiss(ReadOnlyTargetRules target) : base(target)
    {
        PublicDependencyModuleNames.AddRange(new[] { "Core", "CoreUObject", "Engine" });
        string native = Path.Combine(PluginDirectory, "Native");
        PrivateIncludePaths.Add(native);
        PublicAdditionalLibraries.Add(Path.Combine(native, "hiss_core.dll.lib"));
        RuntimeDependencies.Add("$(TargetOutputDir)/hiss_core.dll", Path.Combine(native, "hiss_core.dll"));
    }
}
