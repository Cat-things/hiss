extends Node

func verify_build(root: String, public_key: String) -> int:
    return HissChecks.verify(ProjectSettings.globalize_path(root), public_key)

func debugger_status() -> int:
    return HissChecks.debugger_status()
