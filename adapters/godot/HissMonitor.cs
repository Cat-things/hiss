using Godot;
using Hiss;

public partial class HissMonitor : Node
{
    private Drift clock;
    public override void _Ready() => clock = new Drift();
    public override void _ExitTree() => clock?.Dispose();
    public int DebuggerStatus() => Checks.Debugger();
    public int Verify(string root, string key) =>
        Checks.Verify(root, System.IO.Path.Combine(root, "hiss-manifest.json"), key);
    public int Tick(double unscaledSeconds) => clock.Tick(unscaledSeconds);
}
