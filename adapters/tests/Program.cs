using System;
using Hiss;
using var score = new ProtectedInt(5);
score.Value += 3;
using var speed = new ProtectedFloat(1.25f);
using var clock = new Drift();
if (score.Value != 8 || speed.Value != 1.25f || clock.Tick(0.01) != 0 || Checks.Debugger() != 0)
    throw new Exception("native adapter failed");
