extends SceneTree

func _initialize():
    var score = HissValue.new()
    score.set_value(42)
    if score.get_value() != 42 or HissChecks.debugger_status() != 0:
        quit(1)
        return
    print("Hiss Godot OK")
    quit(0)
