function hiss_debugger() {
    static probe = external_define("hiss_gm.dll", "gm_debugger", dll_cdecl, ty_real, 0);
    return external_call(probe);
}

function hiss_verify(root, manifest, public_key) {
    static verify = external_define("hiss_gm.dll", "gm_verify", dll_cdecl, ty_real, 3,
        ty_string, ty_string, ty_string);
    return external_call(verify, root, manifest, public_key);
}
