#include "HissSubsystem.h"
#include "hiss.h"

IMPLEMENT_MODULE(FDefaultModuleImpl, Hiss)

int32 UHissSubsystem::VerifyBuild(const FString& Root, const FString& PublicKey)
{
    const FString Manifest = FPaths::Combine(Root, TEXT("hiss-manifest.json"));
    return hiss_verify_build(TCHAR_TO_UTF8(*Root), TCHAR_TO_UTF8(*Manifest), TCHAR_TO_UTF8(*PublicKey));
}

int32 UHissSubsystem::DebuggerStatus()
{
    return hiss_debugger_present();
}
