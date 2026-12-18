#pragma once
#include "CoreMinimal.h"
#include "Subsystems/GameInstanceSubsystem.h"
#include "HissSubsystem.generated.h"

UCLASS()
class HISS_API UHissSubsystem : public UGameInstanceSubsystem
{
    GENERATED_BODY()
public:
    UFUNCTION(BlueprintCallable, Category="Hiss")
    int32 VerifyBuild(const FString& Root, const FString& PublicKey);

    UFUNCTION(BlueprintCallable, Category="Hiss")
    int32 DebuggerStatus();
};
