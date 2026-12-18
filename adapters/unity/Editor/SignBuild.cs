using System;
using System.Diagnostics;
using System.IO;
using UnityEditor;
using UnityEditor.Build;
using UnityEditor.Build.Reporting;

public sealed class SignBuild : IPostprocessBuildWithReport
{
    public int callbackOrder => int.MaxValue;
    public void OnPostprocessBuild(BuildReport report)
    {
        string key = Environment.GetEnvironmentVariable("HISS_SIGNING_KEY");
        if (string.IsNullOrEmpty(key) || report.summary.platformGroup != BuildTargetGroup.Standalone ||
            report.summary.platform == BuildTarget.StandaloneOSX)
            return;

        string path = report.summary.outputPath;
        string root = Directory.Exists(path) ? path : Path.GetDirectoryName(path);
        var info = new ProcessStartInfo("hiss", $"sign \"{root}\" \"{key}\"") {
            UseShellExecute = false, CreateNoWindow = true
        };
        using (var child = Process.Start(info))
        {
            child.WaitForExit();
            if (child.ExitCode != 0) throw new BuildFailedException("Hiss signing failed");
        }
    }
}
