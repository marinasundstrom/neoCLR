using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

if (args is ["--managed-references"]) { ByReferenceChecks.Run(); Console.WriteLine("PASS managed-reference contracts"); return 0; }
if (args is ["--managed-references", var managedReferenceOutput]) { ByReferenceChecks.Run(managedReferenceOutput); Console.WriteLine("PASS managed-reference contracts and fixtures"); return 0; }

if (args is ["--extended-generic-upcasts", var genericUpcastOutput]) { ExtendedGenericUpcastChecks.Run(genericUpcastOutput); return 0; }
if (args is ["--extended-primitive-call", var primitiveCallOutput]) { ExtendedPrimitiveCallChecks.Run(primitiveCallOutput); return 0; }
if (args is ["--method-finality", var finalityCore]) { MethodFinalityChecks.Run(); MethodFinalityChecks.InspectCore(finalityCore); return 0; }
if (args is ["--method-finality"]) { MethodFinalityChecks.Run(); return 0; }
if (args is ["--inspect-imported-explicit-properties", var explicitPropertyImage]) { ExtendedImportedExplicitChecks.InspectProperties(explicitPropertyImage); return 0; }
if (args is ["--extended-imported-explicit", var importedExplicitOutput]) { ExtendedImportedExplicitChecks.Run(importedExplicitOutput); return 0; }
if (args is ["--extended-value-unions"]) { ExtendedValueUnionChecks.Run(); return 0; }
if (args is ["--extended-value-unions", var valueUnionOutput]) { ExtendedValueUnionChecks.Run(valueUnionOutput); return 0; }
if (args is ["--extended-primitive-unions"]) { ExtendedPrimitiveUnionChecks.Run(); return 0; }
if (args is ["--extended-function-unions", var functionUnionOutput]) { ExtendedFunctionUnionChecks.Run(functionUnionOutput); return 0; }
if (args is ["--extended-function-unions", var functionUnionOutputWithCore, var functionUnionCore]) { ExtendedFunctionUnionChecks.Run(functionUnionOutputWithCore, functionUnionCore); return 0; }
if (args is ["--extended-function-casts", var functionCastOutput]) { ExtendedFunctionCastChecks.Run(functionCastOutput); return 0; }
if (args is ["--extended-function-casts", var functionCastOutputWithCore, var functionCastCore]) { ExtendedFunctionCastChecks.Run(functionCastOutputWithCore, functionCastCore); return 0; }
if (args is ["--extended-composition-casts", var compositionCastOutput]) { ExtendedCompositionCastChecks.Run(compositionCastOutput); return 0; }
if (args is ["--extended-composition-casts", var compositionCastOutputWithCore, var compositionCastCore]) { ExtendedCompositionCastChecks.Run(compositionCastOutputWithCore, compositionCastCore); return 0; }
if (args is ["--extended-mixed-structural-constraints", var mixedStructuralOutput]) { ExtendedMixedStructuralConstraintChecks.Run(mixedStructuralOutput); return 0; }
if (args is ["--extended-mixed-structural-constraints", var mixedProviderOutput, var mixedCore]) { ExtendedMixedStructuralConstraintChecks.Run(mixedProviderOutput, mixedCore); return 0; }
if (args is ["--extended-constructed-structural-constraints", var constructedStructuralOutput]) { ExtendedConstructedStructuralConstraintChecks.Run(constructedStructuralOutput); return 0; }
if (args is ["--extended-imported-structural-constraints", var importedStructuralOutput]) { ExtendedImportedStructuralConstraintChecks.Run(importedStructuralOutput); return 0; }
if (args is ["--extended-structural-constraints", var structuralConstraintOutput]) { ExtendedStructuralConstraintChecks.Run(structuralConstraintOutput); return 0; }
if (args is ["--extended-multiple-constraints", var multipleProviderOutput, var multipleCore]) { ExtendedMultipleConstraintChecks.Run(multipleProviderOutput, multipleCore); return 0; }
if (args is ["--extended-multiple-constraints", var multipleConstraintOutput]) { ExtendedMultipleConstraintChecks.Run(multipleConstraintOutput); return 0; }
if (args is ["--extended-imported-constraints", var importedConstraintOutput]) { ExtendedImportedConstraintChecks.Run(importedConstraintOutput); return 0; }
if (args is ["--extended-pointer-casts", var pointerCastOutput]) { ExtendedPointerCastChecks.Run(pointerCastOutput); return 0; }
if (args is ["--extended-tuple-stores", var tupleStoreOutput]) { ExtendedTupleStoreChecks.Run(tupleStoreOutput); return 0; }
if (args is ["--extended-constrained", var constrainedOutput]) { ExtendedConstrainedChecks.Run(constrainedOutput); return 0; }
if (args is ["--extended-type-attributes", var typeAttributeOutput]) { Directory.CreateDirectory(typeAttributeOutput); ExtendedTypeAttributeChecks.Run(typeAttributeOutput); return 0; }
if (args is ["--extended-array-members", var arrayMembersOutput]) { ExtendedArrayMemberChecks.Run(arrayMembersOutput); return 0; }
if (args is ["--extended-generic-interfaces", var genericInterfaceOutput]) { ExtendedGenericInterfaceChecks.Run(genericInterfaceOutput); return 0; }
if (args is ["--extended-system-namespace", var systemNamespaceOutput]) { ExtendedSystemNamespaceChecks.Run(systemNamespaceOutput); return 0; }
if (args is ["--extended-nominal-constraints", var nominalConstraintOutput]) { ExtendedNominalConstraintChecks.Run(nominalConstraintOutput); return 0; }
if (args is ["--extended-generic-explicit", var genericExplicitOutput]) { ExtendedGenericExplicitChecks.Run(genericExplicitOutput); return 0; }
if (args is ["--extended-projected-boxing", var projectedBoxingOutput]) { ExtendedProjectedBoxingChecks.Run(projectedBoxingOutput); return 0; }
if (args is ["--extended-nominal-tokens", var tokenOutput]) { ExtendedNominalTokenChecks.Run(tokenOutput); return 0; }
if (args is ["--extended-imported-constructed-isinst", var importedConstructedIsinstOutput])
{
    ExtendedImportedConstructedIsinstChecks.Run(importedConstructedIsinstOutput);
    return 0;
}
if (args is ["--extended-imported-constructed-tokens", var importedConstructedTokensOutput])
{
    ExtendedImportedConstructedTokenChecks.Run(importedConstructedTokensOutput);
    return 0;
}
if (args is ["--extended-generic-value-receivers", var genericValueReceiversOutput])
{
    ExtendedGenericValueReceiverChecks.Run(genericValueReceiversOutput);
    return 0;
}
if (args is ["--extended-constructed-generic-interfaces", var constructedGenericInterfacesOutput])
{
    ExtendedConstructedGenericInterfaceChecks.Run(constructedGenericInterfacesOutput);
    return 0;
}
if (args is ["--extended-constructed-generic-methods", var constructedGenericMethodsOutput])
{
    ExtendedConstructedGenericMethodChecks.Run(constructedGenericMethodsOutput);
    return 0;
}
if (args is ["--extended-imported-generic-class", var importedGenericClassOutput])
{
    ExtendedImportedGenericClassChecks.Run(importedGenericClassOutput);
    return 0;
}
if (args is ["--extended-imported-generic-interface", var importedGenericInterfaceOutput])
{
    ExtendedImportedGenericInterfaceChecks.Run(importedGenericInterfaceOutput);
    return 0;
}
if (args is ["--extended-imported-generic-calls", var importedGenericOutput]) { ExtendedImportedGenericCallChecks.Run(importedGenericOutput); return 0; }
if (args is ["--extended-generic-virtual", var genericVirtualOutput]) { ExtendedGenericVirtualChecks.Run(genericVirtualOutput); return 0; }
if (args is ["--verify-raven-return-attributes", var ravenReturnImage]) { ExtendedReturnAttributeChecks.VerifyRaven(ravenReturnImage); return 0; }
if (args is ["--verify-raven-field-attributes", var ravenFieldImage]) { ExtendedFieldAttributeChecks.VerifyRaven(ravenFieldImage); return 0; }
if (args is ["--verify-raven-generic-parameter-attributes", var ravenGenericAttributeImage]) { ExtendedGenericParameterAttributeChecks.VerifyRaven(ravenGenericAttributeImage); return 0; }
if (args is ["--extended-structural-attributes", var structuralAttributeOutput]) { ExtendedStructuralAttributeChecks.Run(structuralAttributeOutput); return 0; }
if (args is ["--extended-reference-upcasts", var upcastOutput]) { ExtendedReferenceUpcastChecks.Run(upcastOutput); return 0; }
if (args is ["--extended-type-values", var typeValueOutput]) { ExtendedTypeValueChecks.Run(typeValueOutput); return 0; }
if (args is ["--extended-generic-parameter-attributes", var genericAttributeOutput]) { ExtendedGenericParameterAttributeChecks.Run(genericAttributeOutput); return 0; }
if (args is ["--extended-property-attributes", var propertyOutput]) { ExtendedPropertyAttributeChecks.Run(propertyOutput); return 0; }
if (args is ["--verify-raven-property-attributes", var ravenPropertyImage]) { ExtendedPropertyAttributeChecks.VerifyRaven(ravenPropertyImage); return 0; }
if (args is ["--extended-field-attributes", var fieldOutput]) { ExtendedFieldAttributeChecks.Run(fieldOutput); return 0; }
if (args is ["--extended-return-attributes", var returnOutput]) { ExtendedReturnAttributeChecks.Run(returnOutput); return 0; }
if (args is ["--extended-parameter-attributes", var output]) { ExtendedParameterAttributeChecks.Run(output); return 0; }
if (args is ["--extended-type-handle", var typeHandleOutput]) { ExtendedTypeHandleBindingChecks.Run(typeHandleOutput); return 0; }
if (args is ["--extended-internal-owners", var internalOwnersOutput]) { ExtendedInternalOwnerChecks.Run(internalOwnersOutput); return 0; }
if (args is ["--extended-unit-boxes", var unitBoxesOutput]) { ExtendedUnitBoxChecks.Run(unitBoxesOutput); return 0; }
if (args is ["--extended-imported-init-raven", var initProvider, var initHarness]) { ExtendedImportedInitChecks.RunRaven(initProvider, initHarness); return 0; }
if (args is ["--authored-init-raven", var symbolInitProvider, var symbolInitOutput]) { AuthoredInitReferenceChecks.RunRaven(symbolInitProvider, symbolInitOutput); return 0; }
if (args is ["--array-address-raven", var addressProvider, var addressHarness]) { ExtendedArrayAddressChecks.RunRaven(addressProvider, addressHarness); return 0; }
if (args is ["--compact-array-raven", var compactInput, var compactOutput]) { ExtendedCompactArrayChecks.RewriteRaven(compactInput, compactOutput); return 0; }
if (args is ["--compact-double-array-raven", var doubleInput, var doubleOutput]) { ExtendedCompactArrayChecks.RewriteRaven(doubleInput, doubleOutput, 0x99, 0xa1); return 0; }
if (args is ["--compact-byte-array-raven", var byteInput, var byteOutput]) { ExtendedCompactArrayChecks.RewriteRaven(byteInput, byteOutput, 0x91, 0x9c); return 0; }
if (args is ["--compact-reference-array-raven", var compactReferenceInput, var compactReferenceOutput]) { ExtendedCompactArrayChecks.RewriteRaven(compactReferenceInput, compactReferenceOutput, 0x9a, 0xa2); return 0; }
if (args is ["--compact-native-array-raven", var nativeInput, var nativeOutput]) { ExtendedCompactArrayChecks.RewriteRaven(nativeInput, nativeOutput, 0x97, 0x9b); return 0; }
if (args is ["--extended-reference-compact-arrays", var referenceCompactOutput]) { ExtendedReferenceCompactArrayChecks.Run(referenceCompactOutput); return 0; }
if (args is ["--extended-native-compact-arrays", var nativeCompactOutput]) { ExtendedNativeCompactArrayChecks.Run(nativeCompactOutput); return 0; }
if (args is ["--string-scope-audit", var stringScopeAuditOutput]) { ExtendedStringScopeAudit.Run(stringScopeAuditOutput); return 0; }
if (args is ["--native-index-raven", var nativeIndexProvider, var nativeIndexHarness]) { ExtendedNativeIndexChecks.RunRaven(nativeIndexProvider, nativeIndexHarness); return 0; }
if (args is ["--native-length-raven", var nativeLengthProvider, var nativeLengthHarness]) { ExtendedNativeLengthChecks.RunRaven(nativeLengthProvider, nativeLengthHarness); return 0; }
if (args is ["--extended-native-stack", var nativeStackOutput]) { ExtendedNativeStackChecks.Run(nativeStackOutput); return 0; }
if (args is ["--extended-native-lengths", var nativeLengthOutput]) { ExtendedNativeLengthChecks.Run(nativeLengthOutput); return 0; }
if (args is ["--extended-native-indices", var nativeIndicesOutput]) { ExtendedNativeIndexChecks.Run(nativeIndicesOutput); return 0; }
if (args is ["--extended-boolean-compact-arrays", var booleanCompactOutput]) { ExtendedNarrowCompactArrayChecks.RunBoolean(booleanCompactOutput); return 0; }
if (args is ["--extended-narrow-compact-arrays", var narrowCompactOutput]) { ExtendedNarrowCompactArrayChecks.Run(narrowCompactOutput); return 0; }
if (args is ["--extended-wide-compact-arrays", var wideCompactOutput]) { ExtendedWideCompactArrayChecks.Run(wideCompactOutput); return 0; }
if (args is ["--extended-compact-arrays", var compactArrayOutput]) { ExtendedCompactArrayChecks.Run(compactArrayOutput); return 0; }
if (args is ["--extended-array-addresses", var addressOutput]) { ExtendedArrayAddressChecks.Run(addressOutput); return 0; }
if (args is ["--extended-imported-enum-arrays", var enumArrayOutput]) { ExtendedImportedEnumArrayChecks.Run(enumArrayOutput); return 0; }
if (args is ["--extended-imported-enum-boxes", var enumBoxOutput]) { ExtendedImportedEnumBoxChecks.Run(enumBoxOutput); return 0; }
if (args is ["--extended-imported-enum-storage", var enumStorageOutput]) { ExtendedImportedEnumStorageChecks.Run(enumStorageOutput); return 0; }
if (args is ["--extended-imported-enums", var importedEnumOutput]) { ExtendedImportedEnumChecks.Run(importedEnumOutput); return 0; }
if (args is ["--authored-init-references", var authoredInitOutput]) { AuthoredInitReferenceChecks.Run(authoredInitOutput); return 0; }
if (args is ["--extended-imported-init", var importedInitOutput]) { ExtendedImportedInitChecks.Run(importedInitOutput); return 0; }
if (args is ["--extended-dependent-arities", var dependentAritiesOutput]) { ExtendedDependentArityChecks.Run(dependentAritiesOutput); return 0; }
if (args is ["--extended-unit-binding", var unitBindingOutput]) { ExtendedUnitBindingChecks.Run(unitBindingOutput); return 0; }
if (args is ["--extended-pointers", var extendedPointerOutput]) { ExtendedPointerChecks.Run(extendedPointerOutput); return 0; }
if (args is ["--extended-nested-generics", var nestedGenericOutput]) { ExtendedNestedGenericChecks.Run(nestedGenericOutput); return 0; }
if (args is ["--extended-closed-hierarchies", var closedHierarchyOutput]) { ExtendedClosedHierarchyChecks.Run(closedHierarchyOutput); return 0; }
if (args is ["--extended-category-constraints", var categoryConstraintsOutput]) { ExtendedCategoryConstraintChecks.Run(categoryConstraintsOutput); return 0; }
if (args is ["--extended-static-storage", var staticStorageOutput]) { ExtendedStaticStorageChecks.Run(staticStorageOutput); return 0; }
if (args is ["--extended-value-binding", var valueBindingOutput]) { ExtendedValueBindingChecks.Run(valueBindingOutput); return 0; }
if (args is ["--extended-string-construction", var stringConstructionOutput]) { ExtendedStringConstructionChecks.Run(stringConstructionOutput); return 0; }
if (args is ["--extended-array-fields", var arrayFieldsOutput]) { ExtendedArrayFieldChecks.Run(arrayFieldsOutput); return 0; }
if (args is ["--extended-init-setters", var initSettersOutput]) { ExtendedInitSetterChecks.Run(initSettersOutput); return 0; }
if (args is ["--extended-readonly-fields", var readonlyFieldsOutput]) { ExtendedReadonlyFieldChecks.Run(readonlyFieldsOutput); return 0; }
if (args is ["--extended-constructed-storage", var constructedStorageOutput]) { ExtendedConstructedStorageChecks.Run(constructedStorageOutput); return 0; }
if (args is ["--extended-native-integers", var nativeIntegersOutput]) { ExtendedNativeIntegerChecks.Run(nativeIntegersOutput); return 0; }
if (args is ["--extended-wide-integers", var wideIntegersOutput]) { ExtendedWideIntegerChecks.Run(wideIntegersOutput); return 0; }
if (args is ["--extended-callable-fields", var callableFieldsOutput]) { ExtendedCallableFieldChecks.Run(callableFieldsOutput); return 0; }
if (args is ["--extended-memory-views", var extendedViewsOutput]) { ExtendedMemoryViewChecks.Run(extendedViewsOutput); return 0; }
if (args is ["--extended-nominal-initialization", var nominalInitOutput]) { ExtendedNominalInitializationChecks.Run(nominalInitOutput); return 0; }
if (args is ["--extended-generic-calls", var callsOutput]) { ExtendedGenericCallChecks.Run(callsOutput); return 0; }
if (args is ["--extended-generic-fields", var fieldsOutput]) { ExtendedGenericFieldChecks.Run(fieldsOutput); return 0; }
if (args is ["--extended-generic-initialization", var initializationOutput]) { ExtendedGenericInitializationChecks.Run(initializationOutput); return 0; }
if (args is ["--extended-generic-declarations", var genericOutput]) { ExtendedGenericDeclarationChecks.Run(genericOutput); return 0; }
if (args is ["--extended-arithmetic", var arithmeticOutput]) { ExtendedArithmeticChecks.Run(arithmeticOutput); return 0; }
if (args is ["--extended-literal-fields", var literalOutput]) { ExtendedLiteralFieldChecks.Run(literalOutput); return 0; }
if (args is ["--extended-owned-strings", var ownedStringsOutput]) { ExtendedOwnedStringChecks.Run(ownedStringsOutput); return 0; }
if (args is ["--extended-owned-bases", var ownedBasesOutput]) { ExtendedOwnedBaseChecks.Run(ownedBasesOutput); return 0; }
if (args is ["--extended-owned-box", var ownedBoxOutput]) { ExtendedOwnedBoxChecks.Run(ownedBoxOutput); return 0; }
if (args is ["--extended-method-scoped-owner", var methodScopedOwnerOutput]) { ExtendedMethodScopedOwnerChecks.Run(methodScopedOwnerOutput); return 0; }
if (args is ["--extended-enum-foundation", var enumFoundationOutput]) { ExtendedEnumFoundationChecks.Run(enumFoundationOutput); return 0; }
if (args is ["--extended-boxing-core", var boxingCoreOutput]) { ExtendedBoxingCoreChecks.Run(boxingCoreOutput); return 0; }
if (args is ["--extended-imported-grapheme", var graphemeImportOutput]) { ExtendedImportedGraphemeChecks.Run(graphemeImportOutput); return 0; }
if (args is ["--extended-imported-boxes", var boxesOutput]) { ExtendedImportedBoxChecks.Run(boxesOutput); return 0; }
if (args is ["--extended-imported-nested", var importedNestedOutput]) { ExtendedImportedNestedChecks.Run(importedNestedOutput); return 0; }
if (args is ["--extended-imported-interface-edges", var interfaceEdgesOutput]) { ExtendedImportedInterfaceEdgeChecks.Run(interfaceEdgesOutput); return 0; }
if (args is ["--extended-imported-interfaces", var importedInterfacesOutput]) { ExtendedImportedInterfaceChecks.Run(importedInterfacesOutput); return 0; }
if (args is ["--extended-imported-value-fields", var importedValueFieldsOutput]) { ExtendedImportedValueFieldChecks.Run(importedValueFieldsOutput); return 0; }
if (args is ["--extended-imported-constructors", var importedConstructorsOutput]) { ExtendedImportedConstructorChecks.Run(importedConstructorsOutput); return 0; }
if (args is ["--extended-imported-fields", var importedFieldsOutput]) { ExtendedImportedFieldChecks.Run(importedFieldsOutput); return 0; }
if (args is ["--extended-imported-storage", var importedStorageOutput]) { ExtendedImportedStorageChecks.Run(importedStorageOutput); return 0; }
if (args is ["--extended-imported-constructed-methods", var constructedImportOutput]) { ExtendedImportedConstructedMethodChecks.Run(constructedImportOutput); return 0; }
if (args is ["--extended-imported-generic-signatures", var genericSignatureOutput]) { ExtendedImportedGenericSignatureChecks.Run(genericSignatureOutput); return 0; }
if (args is ["--extended-imported-signatures", var signatureOutput]) { ExtendedImportedSignatureChecks.Run(signatureOutput); return 0; }
if (args is ["--extended-nominal", var nominalOutput]) { ExtendedNominalChecks.Run(nominalOutput); return 0; }
if (args is ["--extended-inheritance", var inheritanceOutput]) { ExtendedSelfChecks.Run(inheritanceOutput, true); return 0; }
if (args is ["--extended-self-interfaces", var selfInterfacesOutput]) { ExtendedSelfInterfaceChecks.Run(selfInterfacesOutput); return 0; }
if (args is ["--extended-internal-calls", var internalCallsOutput]) { ExtendedInternalCallChecks.Run(internalCallsOutput); return 0; }
if (args is ["--extended-floating-conversions", var floatingConversionsOutput]) { ExtendedFloatingConversionChecks.Run(floatingConversionsOutput); return 0; }
if (args is ["--extended-terminal-failure", var failureOutput]) { ExtendedTerminalFailureChecks.Run(failureOutput); return 0; }
if (args is ["--extended-value-operations", var valueOperationsOutput]) { ExtendedValueOperationChecks.Run(valueOperationsOutput); return 0; }
if (args is ["--extended-generic-methods", var genericMethodsOutput]) { ExtendedGenericMethodChecks.Run(genericMethodsOutput); return 0; }
if (args is ["--extended-self", var selfOutput]) { ExtendedSelfChecks.Run(selfOutput); return 0; }

if (args is ["--extended-callbacks", var callbackOutput]) { ExtendedCallbackChecks.Run(callbackOutput); return 0; }
if (args is ["--callbacks-dotnet", var callbackConsumer, var callbackLibrary]) { ExtendedCallbackChecks.CheckDotNet(callbackConsumer, callbackLibrary); return 0; }

if (args is ["--functions-dotnet", var functionConsumer, var functionLibrary]) { ExtendedFunctionChecks.CheckDotNet(functionConsumer, functionLibrary); return 0; }

if (args is ["--extended-functions", var functionOutput]) { ExtendedFunctionChecks.Run(functionOutput); return 0; }

if (args is ["--finally-authoring", var authoringOutput]) { FinallyAuthoringChecks.Run(authoringOutput); return 0; }

if (args is ["--finally", var finallyOutput]) { ExtendedFinallyChecks.Run(finallyOutput); return 0; }
if (args is ["--finally-dotnet", var finallyConsumer, var finallyLibrary]) { ExtendedFinallyChecks.CheckRaven(finallyConsumer, finallyLibrary); return 0; }

if (args is ["--switch-dotnet", var switchConsumer, var switchLibrary]) { ExtendedSwitchChecks.CheckRavenDotNet(switchConsumer, switchLibrary); return 0; }

if (args is ["--switch", var switchOutput]) { ExtendedSwitchChecks.Run(switchOutput); return 0; }

if (args is ["--null-flows", var nullOutput]) { ExtendedNullFlowChecks.Run(nullOutput); return 0; }
if (args is ["--null-dotnet", var nullInput]) { ExtendedNullFlowChecks.CheckRavenDotNet(nullInput); return 0; }

if (args is ["--reference-dotnet", var referenceInput]) { ExtendedReferenceBranchChecks.CheckRavenDotNet(referenceInput); return 0; }

if (args is ["--reference-branches", var referenceOutput]) { ExtendedReferenceBranchChecks.Run(referenceOutput); return 0; }

if (args is ["--floating-branches"]) { ExtendedFloatingBranchChecks.Run(); return 0; }

if (args is ["--comparison-branch-report", var comparisonInput, var comparisonOutput]) { ExtendedBranchChecks.Report(comparisonInput, comparisonOutput); return 0; }

if (args is ["--extended-branches", var branchOutput]) { ExtendedBranchChecks.Run(branchOutput); return 0; }

if (args is ["--boolean-stack"]) { FlowChecks.Run(); LocalChecks.Run(); UnaryIntegerChecks.Run(); BitOperationChecks.Run(); ShiftChecks.Run(); IntegerArithmeticChecks.Division(); IntegerArithmeticChecks.Remainder(); BooleanStackChecks.Run(); CheckedArithmeticChecks.Run(); CheckedConversionChecks.Run(); Int64Checks.Run(); PrimitiveSignatureChecks.Run(); ReservedArrayChecks.Run(); return 0; }

if (args is ["--extended-locals", var extendedLocalOutput]) { ExtendedLocalChecks.Run(extendedLocalOutput); return 0; }

if (args is ["--extended-modules", var moduleOutput]) { ExtendedModuleChecks.Run(moduleOutput); return 0; }

if (args is ["--authored-value-field-signatures"]) { AuthoredValueFieldSignatureChecks.Run(); return 0; }
if (args is ["--authored-array-references"]) { AuthoredArrayReferenceChecks.Run(); return 0; }

if (args is ["--extended-arrays", var arrayOutput]) { ExtendedArrayChecks.Run(arrayOutput); return 0; }

if (args is ["--extended-parameters", var parameterOutput]) { ExtendedParameterChecks.Run(parameterOutput); return 0; }

if (args is ["--extended-typespecs", var typeSpecOutput]) { ExtendedTypeSpecChecks.Run(typeSpecOutput); return 0; }

if (args is ["--extended-intersections", var intersectionOutput]) { ExtendedIntersectionChecks.Run(intersectionOutput); return 0; }

if (args is ["--extended-unions", var unionOutput]) { ExtendedUnionChecks.Run(unionOutput); return 0; }

if (args is ["--extended-cli", var extendedOutput]) { ExtendedCliChecks.Run(extendedOutput); return 0; }

if (args is ["--type-attributes"]) { TypeAttributeChecks.Run(); return 0; }

if (args is ["--constructor-delegation"]) { ConstructorDelegationChecks.Run(); return 0; }

if (args is ["--extended-generic-interface-helper", var genericHelperOutput]) { ExtendedStaticInterfaceHelperChecks.Run(genericHelperOutput, generic: true); return 0; }
if (args is ["--extended-static-interface-property", var propertyHelperOutput]) { ExtendedStaticInterfaceHelperChecks.Run(propertyHelperOutput, property: true); return 0; }
if (args is ["--extended-static-interface-helper", var helperOutput]) { ExtendedStaticInterfaceHelperChecks.Run(helperOutput); return 0; }
if (args is ["--static-interface-helpers"]) { StaticInterfaceHelperChecks.Run(); StaticInterfaceChecks.Run(); ConstrainedInterfaceChecks.Run(); ImportedInterfaceChecks.Run(); return 0; }

if (args is ["--extended-method-bounds", var methodBoundOutput]) { ExtendedMethodBoundChecks.Run(methodBoundOutput); return 0; }
if (args is ["--extended-function-returns", var functionReturnOutput]) { ExtendedFunctionReturnChecks.Run(functionReturnOutput); return 0; }
if (args is ["--extended-generic-isinst", var genericIsinstOutput]) { ExtendedGenericIsinstChecks.Run(genericIsinstOutput); return 0; }
if (args is ["--extended-tuple-construction", var tupleConstructionOutput]) { ExtendedTupleConstructionChecks.Run(tupleConstructionOutput); return 0; }
if (args is ["--extended-array-casts", var arrayCastOutput]) { ExtendedArrayCastChecks.Run(arrayCastOutput); return 0; }
if (args is ["--extended-constructed-isinst", var constructedIsinstOutput]) { ExtendedConstructedIsinstChecks.Run(constructedIsinstOutput); return 0; }
if (args is ["--extended-function-constraints", var functionConstraintOutput]) { ExtendedFunctionConstraintChecks.Run(functionConstraintOutput); return 0; }
if (args is ["--extended-method-attributes", var methodAttributeOutput]) { ExtendedMethodAttributeChecks.Run(methodAttributeOutput); return 0; }
if (args is ["--extended-bound-methods", var boundOutput]) { ExtendedBoundMethodChecks.Run(boundOutput); return 0; }
if (args is ["--extended-explicit-methods", var explicitOutput]) { ExtendedExplicitChecks.Run(explicitOutput); return 0; }
if (args is ["--extended-unconstrained-boxes", var unconstrainedOutput]) { ExtendedUnconstrainedBoxChecks.Run(unconstrainedOutput); return 0; }
if (args is ["--extended-parameter-array", var parameterArrayOutput]) { ExtendedParameterArrayChecks.Run(parameterArrayOutput); return 0; }
if (args is ["--extended-tuple-read", var tupleReadOutput]) { ExtendedTupleReadChecks.Run(tupleReadOutput); return 0; }
if (args is ["--extended-to-float", var toFloatOutput]) { ExtendedToFloatChecks.Run(toFloatOutput); return 0; }

if (args is ["--extended-generic-boxes", var boxOutput]) { ExtendedGenericBoxChecks.Run(boxOutput); return 0; }

if (args is ["--extended-method-categories", var categoryOutput]) { ExtendedMethodCategoryChecks.Run(categoryOutput); return 0; }

if (args is ["--extended-array-length", var lengthOutput]) { ExtendedArrayLengthChecks.Run(lengthOutput); return 0; }

if (args is ["--extended-out", var outOutput]) { ExtendedOutParameterChecks.Run(outOutput); return 0; }

if (args is ["--extended-parameter-defaults", var defaultsOutput]) { ExtendedParameterDefaultChecks.Run(defaultsOutput); return 0; }

if (args is ["--parameter-defaults"]) { ParameterDefaultChecks.Run(); return 0; }

if (args is ["--generic-interfaces"]) { GenericInterfaceChecks.Run(); return 0; }

if (args is ["--inlining"]) { InliningChecks.Run(); return 0; }

if (args is ["--pointer-memory-access"])
{
    PointerSignatureChecks.Run();
    LocalObjectChecks.Run();
    ByReferenceChecks.Run();
    OutParameterChecks.Run();
    Console.WriteLine("PASS pointer access and local/byref/out memory contracts");
    return 0;
}

if (args is ["--interface-type-constraints"]) { InterfaceTypeConstraintChecks.Run(); return 0; }

if (args is ["--pointer-signatures"]) { PointerSignatureChecks.Run(); return 0; }

if (args is ["--generic-definition-tokens"]) { GenericDefinitionTokenChecks.Run(); return 0; }

if (args is ["--function-count"]) { FunctionNamespaceChecks.FunctionCount(); return 0; }

if (args is ["--text-overrides"])
{
    TextOverrideReferenceChecks.Run();
    return 0;
}

if (args is ["--nominal-callables"]) { NominalCallableChecks.Run(); return 0; }
if (args is ["--associated-types"]) { AssociatedTypeChecks.Run(); return 0; }
if (args is ["--memory-views"]) { MemoryViewChecks.Run(); return 0; }

if (args is ["--core-base-types"]) { CoreBaseTypeChecks.Run(); return 0; }

if (args is ["--type-initialization"]) { TypeInitializationChecks.Run(); return 0; }

if (args is ["--class-constants"]) { ClassConstantChecks.Run(); return 0; }

if (args is ["--authored-composition-methods"]) { AuthoredCompositionMethodChecks.Run(); return 0; }

if (args is ["--authored-method-bounds"]) { AuthoredMethodBoundChecks.Run(); return 0; }

if (args is ["--external-constructed-bases"]) { ExternalConstructedBaseChecks.Run(); return 0; }

if (args is ["--extended-dependent-body", var dependentBodyOutput]) { ExtendedDependentBodyChecks.Run(dependentBodyOutput); return 0; }
if (args is ["--dependent-function-signatures"]) { DependentFunctionSignatureChecks.Run(); return 0; }
if (args is ["--function-kind-constraint"]) { FunctionKindConstraintChecks.Run(); return 0; }

if (args is ["--imported-special-constraints"]) { ImportedSpecialConstraintChecks.Run(); return 0; }
if (args is ["--abstract-generic-classes"]) { GenericClassVirtualChecks.RunAbstract(); return 0; }
if (args is ["--generic-class-virtuals"]) { GenericClassVirtualChecks.Run(); return 0; }

if (args is ["--constructed-class-bases"]) { ConstructedClassBaseChecks.Run(); return 0; }

if (args is ["--generic-class-bases"]) { GenericClassBaseChecks.Run(); GenericObjectRootChecks.Run(); GenericClassChecks.Run(); return 0; }

if (args is ["--interface-variance"])
{
    InterfaceVarianceChecks.Run();
    NativeDefinitionChecks.Run();
    NativeReaderChecks.Run();
    MetadataLoadContextChecks.Run();
    ConstructedInheritanceChecks.Run();
    Console.WriteLine("PASS existing native declaration and projection regression checks");
    return 0;
}

if (args is ["--tuple-imports", var tupleImportOutput]) { TupleImportChecks.Run(tupleImportOutput); return 0; }

if (args is ["--authored-tuples", var tupleOutput]) { AuthoredTupleChecks.Run(tupleOutput); return 0; }

if (args is ["--composition-imports", var compositionOutput]) { ReferenceCompositionImportChecks.Run(compositionOutput); return 0; }

if (args is ["--authored-structural-constraints", var constraintOutput]) { AuthoredStructuralConstraintChecks.Run(constraintOutput); ExternalIntersectionConstraintChecks.Run(); return 0; }

if (args is ["--nominal-instance-calls"]) { OpenConstrainedCallChecks.NominalInstanceCalls(); return 0; }
if (args is ["--open-constrained-calls"]) { OpenConstrainedCallChecks.Run(); return 0; }

if (args is ["--structural-method-constraints"]) { StructuralMethodConstraintChecks.Run(); GenericMethodConstraintChecks.Run(); return 0; }

if (args is ["--authored-compositions"]) { AuthoredCompositionChecks.Run(); AuthoredCompositionMethodChecks.Run(); return 0; }
if (args is ["--reference-compositions"]) { ReferenceCompositionChecks.Run(); Console.WriteLine("PASS read-only reference compositions"); return 0; }

if (args is ["--static-fields"]) { StaticFieldChecks.Run(); return 0; }

if (args is ["--local-budget", var localOutput]) { LocalBudgetChecks.Run(localOutput); return 0; }

if (args is ["--foreign-imports"]) { ForeignImportChecks.Run(); return 0; }

if (args is ["--generic-object-roots"]) { GenericObjectRootChecks.Run(); Console.WriteLine("PASS generic and nested native Object roots"); return 0; }

if (args is ["--generic-nested-types"]) { GenericNestedTypeChecks.Run(); Console.WriteLine("PASS generic nested types"); return 0; }

if (args is ["--authored-references"]) { AuthoredFunctionReferenceChecks.Run(); Console.WriteLine("PASS authored references"); return 0; }

if (args is ["--module-retention", var moduleInput, var moduleRoots])
{
    var image = System.Text.Json.Nodes.JsonNode.Parse(NeoCLR.Metadata.Experimental.RuntimeAssemblyContainer.Read(File.ReadAllBytes(moduleInput)))!;
    var types = image["types"]!.AsArray();
    var selected = new System.Text.Json.Nodes.JsonArray();
    string? catalogIdentity = null;
    foreach (var type in types)
    {
        if (type!["origin"]?["name"]?.GetValue<string>() is not ("Acme.CoffeeMaker.Machine" or "Acme.CoffeeMaker.Factories.Factory")) continue;
        catalogIdentity ??= type["origin"]!["assembly"]!.GetValue<string>();
        selected.Add(new System.Text.Json.Nodes.JsonObject
        {
            ["definition"] = new System.Text.Json.Nodes.JsonObject
            {
                ["module"] = image["name"]!.DeepClone(),
                ["revision"] = image["revision"]!.DeepClone(),
                ["index"] = types.IndexOf(type)
            },
            ["construct"] = false,
            ["properties"] = false,
            ["getters"] = false,
            ["setters"] = false,
            ["customAttributes"] = false
        });
    }
    if (selected.Count != 2) throw new Exception("Expected the two module-ownership fixture types");
    File.WriteAllText(moduleRoots, new System.Text.Json.Nodes.JsonObject
    {
        ["schemaVersion"] = 4,
        ["types"] = selected,
        ["moduleCatalogs"] = new System.Text.Json.Nodes.JsonArray(catalogIdentity!)
    }.ToJsonString());
    return 0;
}

if (args is ["--aot-attribute-fixture", var attributeInput, var attributeImage, var attributeRoots])
{
    NativeAttributeAotFixture.Write(attributeInput, attributeImage, attributeRoots); return 0;
}

if (args is ["--assembly-attributes"]) { AssemblyAttributeChecks.Run(); return 0; }
if (args is ["--assembly-attributes", var assemblyAttributeOutput]) { AssemblyAttributeChecks.Run(assemblyAttributeOutput); return 0; }

if (args is ["--generic-attributes"]) { GenericAttributeChecks.Run(); return 0; }
if (args is ["--storage-attributes"]) { StorageAttributeChecks.Run(); return 0; }
if (args is ["--return-attributes"]) { ReturnAttributeChecks.Run(); return 0; }
if (args is ["--member-attributes"]) { MemberAttributeChecks.Run(); return 0; }
if (args is ["--member-attributes", var attributeOutput]) { MemberAttributeChecks.Run(attributeOutput); return 0; }

if (args is ["--primitive-base"]) { PrimitiveBaseChecks.Run(); return 0; }
if (args is ["--method-class-bounds"]) { MethodClassConstraintChecks.Run(); return 0; }

if (args is ["--method-categories"]) { MethodCategoryConstraintChecks.Run(); return 0; }
if (args is ["--enum-definitions"]) { EnumChecks.Run(); return 0; }
if (args is ["--enum-base"]) { EnumBaseChecks.Run(); return 0; }
if (args is ["--value-type-base"]) { ValueTypeBaseChecks.Run(); return 0; }
if (args is ["--extended-imported-constructed-base", var importedConstructedBaseOutput]) { ExtendedImportedConstructedBaseChecks.Run(importedConstructedBaseOutput); return 0; }
if (args is ["--extended-constructed-base", var constructedBaseOutput]) { ExtendedConstructedBaseChecks.Run(constructedBaseOutput); return 0; }
if (args is ["--extended-generic-abstract-base", var genericAbstractBaseOutput]) { ExtendedAbstractBaseChecks.Run(genericAbstractBaseOutput, generic: true); return 0; }
if (args is ["--extended-abstract-base", var abstractBaseOutput]) { ExtendedAbstractBaseChecks.Run(abstractBaseOutput); return 0; }
if (args is ["--extended-external-base", var extendedBaseOutput]) { ExtendedExternalBaseChecks.Run(extendedBaseOutput); return 0; }
if (args is ["--external-class-base"]) { ExternalClassBaseAuthoringChecks.Run(); return 0; }
if (args is ["--external-class-base", var baseOutput]) { ExternalClassBaseAuthoringChecks.Run(baseOutput); return 0; }

if (args is ["--class-base-readers"]) { ClassBaseReaderChecks.Run(); ExternalClassBaseReaderChecks.Run(); return 0; }

if (args is ["--init-accessors"]) { NativeInitAccessorChecks.Run(); return 0; }

if (args is ["--check-module-consumer", var moduleConsumer])
{
    var assembly = AssemblyDefinition.ReadNativeAssembly(File.ReadAllBytes(moduleConsumer));
    var modules = assembly.GetModules();
    if (!modules.Select(m => m.Name).SequenceEqual(new[] { "Example.App", "Example.Numbers", "Example.Reserved" }) || modules.Any(m => m.IsProjection))
        throw new Exception("Raven module names or empty module were lost");
    if (modules[2].GetMembers().Count != 0 || modules[1].GetMembers().Single().Name != "Answer")
        throw new Exception("Raven module ownership mismatch");
    var context = new NeoCLR.Metadata.Experimental.Introspection.MetadataLoadContext([assembly]);
    var views = context.GetModules();
    if (!views.Select(module => module.Name).SequenceEqual(modules.Select(module => module.Name)) ||
        views.Any(module => module.Assembly.Name != assembly.Name || module.IsProjection))
        throw new Exception("Raven logical module introspection mismatch");
    foreach (var view in views)
        if (view.GetMembers().Any(member => !ReferenceEquals(member.Module, view)) ||
            view.GetFunctions().Any(function => !ReferenceEquals(function.Module, view)))
            throw new Exception("Raven logical member ownership mismatch");
    Console.WriteLine("PASS Raven explicit and empty logical modules through host introspection"); return 0;
}

if (args.Contains("--character-signatures"))
{
    GraphemeRepresentationChecks.Run();
    CharacterSignatureChecks.Run();
    return 0;
}
if (args.Length >= 1 && args[0] == "--declaration-modules") { DeclarationModuleChecks.Run(args.Length > 1 ? args[1] : null); return 0; }

if (args is ["--erased-values", var valueOutput]) { ErasedValueChecks.Run(valueOutput); return 0; }

if (args is ["--primitive-references"]) { PrimitiveReferenceChecks.Run(); return 0; }

if (args is ["--native-core"]) { NativeCoreChecks.Run(); return 0; }

if (args is ["--assembly-constants"]) { AssemblyConstantChecks.Run(); return 0; }

if (args is ["--external-object-consumer", var externalLibrary, var externalCore, var externalOutput])
{
    ObjectRootChecks.WriteExternalConsumer(externalLibrary, externalCore, externalOutput); return 0;
}
if (args is ["--object-roots"])
{
    ObjectRootChecks.Run(); GenericObjectRootChecks.Run();
    Console.WriteLine("PASS native Object root contracts"); return 0;
}
if (args is ["--check-source-attributes", var attributeLibrary])
{
    SourceAttributeChecks.Check(attributeLibrary); return 0;
}
if (args is ["--generic-object-consumer", var rootLibrary, var rootCore, var rootConsumer])
{
    GenericObjectRootChecks.WriteConsumer(rootLibrary, rootCore, rootConsumer); return 0;
}
if (args is ["--generic-object-root", var rootOutput])
{
    GenericObjectRootChecks.WriteRuntime(rootOutput); return 0;
}
if (args is ["--pointer-allocation", var pointerOutput])
{
    PointerSignatureChecks.WriteRuntime(pointerOutput); return 0;
}
if (args.Length == 3 && args[0] == "--native-integer-inputs")
{
    NativeIntegerChecks.WriteInputs(args[1], args[2]); return 0;
}
if (args.Length == 1 && args[0] == "--nullable-annotations")
{
    NullableAnnotationChecks.Run();
    Console.WriteLine("PASS nullable annotation definitions, CLI round trip and CLR interpretation"); return 0;
}
if (args.Length == 3 && args[0] == "--class-virtual-runtime")
{
    await ClassVirtualChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 1 && args[0] == "--class-base-checks")
{
    ClassBaseAuthoringChecks.Run(); SealedClassChecks.Run(); ClosedClassChecks.Run();
    Console.WriteLine("PASS class base, abstract, sealed and closed-family contracts"); return 0;
}
if (args.Length == 2 && args[0] == "--entry-arguments-image")
{
    File.WriteAllBytes(args[1], NeoCLR.Metadata.Experimental.RuntimeAssemblyContainer.WriteBinary(EntryArgumentChecks.Create())); return 0;
}
if (args.Length == 2 && args[0] == "--inherited-interface-image")
{
    File.WriteAllBytes(args[1], NeoCLR.Metadata.Experimental.RuntimeAssemblyContainer.WriteBinary(InheritedInterfaceChecks.Create())); return 0;
}
if (args is ["--native-owned-parameter-arrays"])
{
    ParameterArrayChecks.RunNativeOwned(); return 0;
}
if (args.Length == 3 && args[0] == "--parameter-arrays")
{
    ParameterArrayChecks.RunNative(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--source-module-runtime")
{
    await SourceModuleInfoChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args is ["--generic-internal-calls", var queueBundle, var queueOutput])
{
    GenericInternalCallChecks.Write(queueBundle, queueOutput); return 0;
}
if (args.Length == 3 && args[0] == "--internal-call-runtime")
{
    await InternalCallChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--type-handle-runtime")
{
    await TypeHandleChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--closed-class-runtime")
{
    await ClosedClassChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--class-base-runtime")
{
    await ClassBaseAuthoringChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--enum-runtime")
{
    await EnumChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--library-pe-runtime")
{
    await LibraryPeProfileChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--native-service-bindings")
{
    NativeServiceBindingChecks.Run(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--native-void-value")
{
    NativeVoidBindingChecks.Run(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--native-erased-value")
{
    NativeErasedValueChecks.Run(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--argument-address-runtime")
{
    await ArgumentAddressChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 5 && args[0] == "--native-comparer-binding")
{
    await NativeComparerBindingChecks.Run(args[1], args[2], args[3], args[4]); return 0;
}
if (args.Length == 3 && args[0] == "--string-root-runtime")
{
    await StringRepresentationChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--array-backing-runtime")
{
    await ArrayBackingChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 5 && args[0] == "--native-string-binding")
{
    await NativeStringBindingChecks.Run(args[1], args[2], args[3], args[4]); return 0;
}
if (args.Length == 3 && args[0] == "--custom-attribute-runtime")
{
    await CustomAttributeChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 5 && args[0] == "--reference-operations-runtime")
{
    await ReferenceOperationChecks.RunRuntime(args[1], args[2], args[3], args[4]); return 0;
}
if (args.Length == 3 && args[0] == "--field-address-runtime")
{
    await FieldAddressChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 5 && args[0] == "--native-value-override")
{
    await NativeValueOverrideChecks.RunRuntime(args[1], args[2], args[3], args[4]); return 0;
}
if (args.Length == 3 && args[0] == "--native-nested-value-runtime")
{
    await ValueConstructorChecks.RunRuntime(args[1], args[2], nested: true, native: true); return 0;
}
if (args.Length == 3 && args[0] == "--native-value-runtime")
{
    await ValueConstructorChecks.RunRuntime(args[1], args[2], native: true); return 0;
}
if (args.Length == 3 && args[0] == "--external-interface-runtime")
{
    await ExternalInterfaceChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--native-owner-runtime")
{
    await NativeGenericOwnerChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--native-generic-runtime")
{
    await NativeGenericMethodChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--reserved-array-runtime")
{
    await ReservedArrayChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--generic-implementation-runtime")
{
    await GenericImplementationChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--constructed-inheritance-runtime")
{
    await ConstructedInheritanceChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--native-binding-integration")
{
    await NativeBindingChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--reference-cast-integration")
{
    await ReferenceCastChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--value-override-integration")
{
    await ValueOverrideChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--function-signature-integration")
{
    await FunctionSignatureChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--nested-import-integration")
{
    await ValueConstructorChecks.RunRuntime(args[1], args[2], nested: true); return 0;
}
if (args.Length == 3 && args[0] == "--nested-type-integration")
{
    await NestedTypeChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--value-constructor-integration")
{
    await ValueConstructorChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--terminal-failure-integration")
{
    await TerminalFailureChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--value-receiver-integration")
{
    await ValueReceiverChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--out-integration")
{
    await OutParameterChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--byref-integration")
{
    await ByReferenceChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--local-object-integration")
{
    await LocalObjectChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--imported-interface-integration")
{
    await ImportedInterfaceChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--imported-value-integration")
{
    await ImportedValueChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--authored-definition-integration")
{
    await AuthoredDefinitionChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--value-type-integration")
{
    await ValueTypeChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--imported-type-integration")
{
    await ImportedTypeChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--interface-dispatch-integration")
{
    await InterfaceDispatchChecks.RunRuntime(args[1], args[2]); return 0;
}
if (args.Length == 3 && args[0] == "--interface-integration")
{
    await InterfaceChecks.RunRuntime(args[1], args[2]);
    return 0;
}
if (args.Length == 3 && args[0] == "--type-constraint-integration")
{
    await TypeConstraintChecks.RunRuntime(args[1], args[2]);
    return 0;
}
if (args.Length == 3 && args[0] == "--generic-class-integration")
{
    await GenericClassChecks.RunRuntime(args[1], args[2]);
    return 0;
}
if (args.Length == 3 && args[0] == "--generic-owner-integration")
{
    await GenericOwnerChecks.RunRuntime(args[1], args[2]);
    return 0;
}

if (args.Length == 3 && args[0] == "--default-integration")
{
    await DefaultValueChecks.RunRuntime(args[1], args[2]);
    return 0;
}

if (args.Length == 3 && args[0] == "--generic-instance-integration")
{
    await GenericInstanceChecks.RunRuntime(args[1], args[2]);
    return 0;
}

if (args.Length == 3 && args[0] == "--generic-integration")
{
    await GenericCallChecks.RunRuntime(args[1], args[2]);
    return 0;
}

if (args.Length == 3 && args[0] == "--indexer-integration")
{
    await IndexedPropertyChecks.RunRuntime(args[1], args[2]);
    return 0;
}

if (args is ["--extended-checked-conversions", var conversionOutput]) { CheckedConversionChecks.Run(conversionOutput, extended: true); return 0; }
if (args is ["--checked-conversions"] or ["--checked-conversions", _])
{
    CheckedConversionChecks.Run(args.Length == 2 ? args[1] : null);
    return 0;
}

if (args is ["--extended-checked-arithmetic", var checkedOutput]) { CheckedArithmeticChecks.Run(checkedOutput, extended: true); return 0; }
if (args is ["--checked-arithmetic"] or ["--checked-arithmetic", _])
{
    CheckedArithmeticChecks.Run(args.Length == 2 ? args[1] : null);
    return 0;
}

if (args.Length == 3 && args[0] == "--array-address-integration")
{
    await ArrayInstructionChecks.RunRuntime(args[1], args[2], addressesOnly: true);
    return 0;
}

if (args.Length == 3 && args[0] == "--array-integration")
{
    await ArrayInstructionChecks.RunRuntime(args[1], args[2]);
    return 0;
}

if (args.Length == 3 && args[0] == "--readonly-field-integration")
{
    await ReadOnlyFieldChecks.RunRuntime(args[1], args[2]);
    return 0;
}

if (args.Length == 3 && args[0] == "--nominal-property-integration")
{
    await InstanceObjectChecks.RunRuntime(args[1], args[2], nominalProperties: true);
    return 0;
}

if (args.Length == 3 && args[0] == "--nominal-field-integration")
{
    await InstanceObjectChecks.RunRuntime(args[1], args[2], nominalFields: true);
    return 0;
}

if (args.Length == 3 && args[0] == "--nominal-signature-integration")
{
    await InstanceObjectChecks.RunRuntime(args[1], args[2], nominalSignatures: true);
    return 0;
}

if (args.Length == 3 && args[0] == "--nominal-local-integration")
{
    await InstanceObjectChecks.RunRuntime(args[1], args[2], nominalLocals: true);
    return 0;
}

if (args.Length == 3 && args[0] == "--instance-object-integration")
{
    await InstanceObjectChecks.RunRuntime(args[1], args[2]);
    return 0;
}

if (args.Length == 3 && args[0] == "--class-field-integration")
{
    await ClassFieldChecks.RunRuntime(args[1], args[2]);
    return 0;
}

if (args.Length == 3 && args[0] == "--function-namespace-integration")
{
    await FunctionNamespaceChecks.RunRuntime(args[1], args[2]);
    return 0;
}

if (args.Length == 3 && args[0] == "--function-visibility-integration")
{
    await FunctionVisibilityChecks.RunRuntime(args[1], args[2]);
    return 0;
}

if (args.Length == 3 && args[0] == "--method-visibility-integration")
{
    await MethodVisibilityChecks.RunRuntime(args[1], args[2]);
    return 0;
}

if (args.Length == 3 && args[0] == "--argument-store-integration")
{
    await ArgumentStoreChecks.RunRuntime(args[1], args[2]);
    return 0;
}

if (args.Length == 3 && args[0] == "--compare-native")
{
    var decoded = NeoCLR.Metadata.Experimental.NativeModuleContainer.Read(File.ReadAllBytes(args[1]));
    if (!System.Text.Json.Nodes.JsonNode.DeepEquals(System.Text.Json.Nodes.JsonNode.Parse(decoded),
        System.Text.Json.Nodes.JsonNode.Parse(File.ReadAllBytes(args[2]))))
        throw new Exception("native assembly values differ from the JSON baseline");
    Console.WriteLine("PASS independent .NET reader: complete native values match JSON baseline");
    return 0;
}

if (args.Length == 2 && args[0] == "--library-json-check")
{
    LibraryBinaryChecks.RoundTripFile(args[1]);
    return 0;
}

if (args.Length == 2 && args[0] == "--emit-library-fixture")
{
    LibraryBinaryChecks.EmitFixture(args[1]);
    return 0;
}

if (args.Length == 3 && args[0] == "--module-integration")
{
    await NativeModuleChecks.RunRuntime(args[1], args[2]);
    return 0;
}

if (args.Length == 3 && args[0] == "--container-integration")
{
    await RuntimeContainerChecks.RunRuntime(args[1], args[2]);
    return 0;
}

if (args.Length == 3 && args[0] == "--native-integration")
{
    await NativeWriterChecks.RunRuntime(args[1], args[2]);
    return 0;
}

if (args.Length == 6 && args[0] == "--runtime-integration")
{
    await RuntimeIntegration.Run(args[1], args[2], args[3], args[4], args[5]);
    return 0;
}

if (args.Length == 3 && args[0] == "--emit-runtime-probe")
{
    WriterChecks.Emit(args[1], AssemblyDefinition.ReadAssembly(File.ReadAllBytes(args[2]), false).Identity);
    return 0;
}

if (args is ["--owned-object-overrides-image", var overrideImage]) { File.WriteAllBytes(overrideImage, NeoCLR.Metadata.Experimental.RuntimeAssemblyContainer.WriteBinary(OwnedObjectOverrideChecks.Create())); return 0; }
if (args is ["--owned-object-overrides"]) { OwnedObjectOverrideChecks.Run(); Console.WriteLine("PASS owned Object overrides"); return 0; }
if (args is ["--object-root-slots-image", var rootImage]) { File.WriteAllBytes(rootImage, NeoCLR.Metadata.Experimental.RuntimeAssemblyContainer.WriteBinary(ObjectSlotChecks.Create())); return 0; }
if (args is ["--object-root-slots"]) { ObjectSlotChecks.Run(); Console.WriteLine("PASS native Object root slots"); return 0; }
if (args is ["--object-root"]) { ObjectRootChecks.Run(); Console.WriteLine("PASS native Object root authoring"); return 0; }

if (args is ["--primitive-representation"]) { PrimitiveRepresentationChecks.Run(); Console.WriteLine("PASS native primitive representation"); return 0; }

// Self-contained executable C# contract tests. No Python, runtime assembly load or external test package.
var tests = new (string Name, Action Body)[]
{
    ("Extended CLI Self declarations", ExtendedSelfChecks.RunContracts),
    ("Extended CLI interface inheritance", ExtendedSelfChecks.RunInheritanceContracts),
    ("Extended CLI nominal declarations", ExtendedNominalChecks.RunContracts),
    ("Extended CLI callbacks", ExtendedCallbackChecks.RunContracts),
    ("Extended CLI structural functions", ExtendedFunctionChecks.RunContracts),
    ("Finally region authoring", () => FinallyAuthoringChecks.Run()),
    ("Owned Object overrides", OwnedObjectOverrideChecks.Run),
    ("Native Object root slots", ObjectSlotChecks.Run),
    ("Native Object root authoring", ObjectRootChecks.Run),
    ("Self-owned native core references", NativeCoreChecks.Run),
    ("Method visibility and reference projection", MethodVisibilityChecks.Run),
    ("Integer shifts and count width validation", ShiftChecks.Run),
    ("Integer bitwise operations and operand validation", BitOperationChecks.Run),
    ("Internal assembly function access", FunctionVisibilityChecks.Run),
    ("Assembly function namespaces", FunctionNamespaceChecks.Run),
    ("Root class and instance field metadata", ClassFieldChecks.Run),
    ("Nominal local identity and aliasing", NominalLocalChecks.Run),
    ("Array signatures, slots and projection", ArraySignatureChecks.Run),
    ("Indexed property signatures and overloads", IndexedPropertyChecks.Run),
    ("Generic method declarations and projection", GenericSignatureChecks.Run),
    ("Generic instantiated and forwarded calls", GenericCallChecks.Run),
    ("Generic instance calls and projection", GenericInstanceChecks.Run),
    ("Typed and generic default initialization", DefaultValueChecks.Run),
    ("Typed local object reads stores and definite assignment", LocalObjectChecks.Run),
    ("Managed-reference signatures calls and projection", ByReferenceChecks.Run),
    ("Output parameters assignment imports and projection", OutParameterChecks.Run),
    ("Value receivers and imported generic output calls", ValueReceiverChecks.Run),
    ("Terminal failure flow and diagnostics", TerminalFailureChecks.Run),
    ("Constrained value interface dispatch", ConstrainedInterfaceChecks.Run),
    ("Byte discriminator storage and conversions", ByteDiscriminatorChecks.Run),
    ("Tagged generic value payload layouts", TaggedValueLayoutChecks.Run),
    ("Direct native nested value constructor import", () => ValueConstructorChecks.Run(nested: true, native: true)),
    ("Direct native value constructor import", () => ValueConstructorChecks.Run(native: true)),
    ("Imported value constructor initialization", () => ValueConstructorChecks.Run()),
    ("Nested definition ownership and execution", NestedTypeChecks.Run),
    ("Generic nested definition ownership", GenericNestedTypeChecks.Run),
    ("Imported nested constructors", () => ValueConstructorChecks.Run(nested: true)),
    ("Structural Function signatures and binding", FunctionSignatureChecks.Run),
    ("Instance callback receiver identity", InstanceFunctionBindingChecks.Run),
    ("Constructed and interface callback bindings", ConstructedFunctionBindingChecks.Run),
    ("String vector entry arguments", EntryArgumentChecks.Run),
    ("Concrete value overrides retain direct dispatch", ValueOverrideChecks.Run),
    ("Reference nullness and runtime type tests", ReferenceOperationChecks.Run),
    ("Mutable owned field addresses", FieldAddressChecks.Run),
    ("Typed boxing and core Object", BoxingChecks.Run),
    ("Type custom attributes and explicit metadata introspection", CustomAttributeChecks.Run),
    ("Generic parameter custom attributes", () => GenericAttributeChecks.Run()),
    ("Storage custom attributes", () => StorageAttributeChecks.Run()),
    ("Return custom attributes", () => ReturnAttributeChecks.Run()),
    ("Member custom attributes and classless discovery", () => MemberAttributeChecks.Run()),
    ("Parameter names survive native and CLI metadata", ParameterNameChecks.Run),
    ("Native callback signatures project canonical generic views", FunctionViewChecks.Run),
    ("Symbol-authored nested value constructors execute on CLR", () => ValueConstructorChecks.Run(nested: true, native: true, authored: true)),
    ("Value override definition and builder authoring", ValueOverrideAuthoringChecks.Run),
    ("UnboxAny preserves exact values and reference identity", UnboxChecks.Run),
    ("Reference casts preserve object identity and dispatch", ReferenceCastChecks.Run),
    ("Constructed interface inheritance", ConstructedInheritanceChecks.Run),
    ("Generic class interface implementation", GenericImplementationChecks.Run),
    ("Checked reserved arrays", ReservedArrayChecks.Run),
    ("Explicit nominal array backing", ArrayBackingChecks.Run),
    ("Core-marked namespace function binding", NamespaceBindingChecks.Run),
    ("Direct native definition materialization", NativeDefinitionChecks.Run),
    ("Native interface variance metadata", InterfaceVarianceChecks.Run),
    ("Authored structural method constraints", () => AuthoredStructuralConstraintChecks.Run()),
    ("Structural method constraint reads", StructuralMethodConstraintChecks.Run),
    ("Experimental native reference composition reads", ReferenceCompositionChecks.Run),
    ("Experimental native composition callable imports", () => ReferenceCompositionImportChecks.Run()),
    ("Native generic static method definitions", NativeGenericMethodChecks.Run),
    ("Native generic class definitions", NativeGenericOwnerChecks.Run),
    ("External native generic signatures", ExternalGenericSignatureChecks.Run),
    ("Explicit interface mappings", ExplicitInterfaceChecks.Run),
    ("External interface declarations", ExternalInterfaceChecks.Run),
    ("Authored native function references", AuthoredFunctionReferenceChecks.Run),
    ("Authored nominal value field signatures", AuthoredValueFieldSignatureChecks.Run),
    ("Definition body generator", GeneratorChecks.Run),
    ("Native parameter passing modes", ParameterModeChecks.Run),
    ("Native Self signatures and scoped views", SelfSignatureChecks.Run),
    ("Native Self implementation substitution", SelfImplementationChecks.Run),
    ("Static interface contracts and inherited Self", StaticInterfaceChecks.Run),
    ("Open method-parameter constrained calls", OpenConstrainedCallChecks.Run),
    ("Method interface bounds, snapshots and introspection", GenericMethodConstraintChecks.Run),
    ("Floating point signatures and execution", FloatingPointChecks.Run),
    ("Integer widths and unsigned execution", IntegerWidthChecks.Run),
    ("Native integer signatures and conversions", NativeIntegerChecks.Run),
    ("Pointer signature round trips and introspection", PointerSignatureChecks.Run),
    ("Generic class with source Object root", GenericObjectRootChecks.Run),
    ("Generic class with ordinary base", GenericClassBaseChecks.Run),
    ("External constructed class bases", ExternalConstructedBaseChecks.Run),
    ("Generic class virtual slots", GenericClassVirtualChecks.Run),
    ("Abstract generic classes", GenericClassVirtualChecks.RunAbstract),
    ("Imported special constraints", ImportedSpecialConstraintChecks.Run),
    ("Native function-kind constraints", FunctionKindConstraintChecks.Run),
    ("Dependent function signatures", DependentFunctionSignatureChecks.Run),
    ("Constructor delegation", ConstructorDelegationChecks.Run),
    ("Constructed class bases", ConstructedClassBaseChecks.Run),
    ("Native primitive declaration representation", PrimitiveRepresentationChecks.Run),
    ("Native String reference representation", StringRepresentationChecks.Run),
    ("Native grapheme declaration representation", GraphemeRepresentationChecks.Run),
    ("Text override references", TextOverrideReferenceChecks.Run),
    ("Metadata-only introspection load context", MetadataLoadContextChecks.Run),
    ("Native nominal signature snapshot and import", NativeNominalSignatureChecks.Run),
    ("Native nominal field snapshot and import", NativeNominalFieldChecks.Run),
    ("External native signature resolution", ExternalNativeSignatureChecks.Run),
    ("Native array signature materialization and import", NativeArraySignatureChecks.Run),
    ("Native property definitions and accessor imports", NativePropertyChecks.Run),
    ("Native init accessors", NativeInitAccessorChecks.Run),
    ("Native interface definitions and dispatch imports", NativeInterfaceDefinitionChecks.Run),
    ("Imported primitive field operands", ImportedFieldChecks.Run),
    ("Local core nominal and Function signatures", LocalCoreSignatureChecks.Run),
    ("Explicit native library bindings preserve CLI reference scope", NativeBindingChecks.Run),
    ("By-value argument address contracts", ArgumentAddressChecks.Run),
    ("Constructed generic static owners", GenericOwnerChecks.Run),
    ("Constructed generic instance classes", GenericClassChecks.Run),
    ("Nominal type constraints", TypeConstraintChecks.Run),
    ("Special type constraints", SpecialConstraintChecks.Run),
    ("Interface declarations", InterfaceChecks.Run),
    ("Interface dispatch", InterfaceDispatchChecks.Run),
    ("Array instructions and execution", ArrayInstructionChecks.Run),
    ("Readonly field construction and projection", ReadOnlyFieldChecks.Run),
    ("Nominal property identity and accessors", NominalPropertyChecks.Run),
    ("Nominal field identity and alias storage", NominalFieldChecks.Run),
    ("Nominal parameter and result identity", NominalSignatureChecks.Run),
    ("Owned property snapshots and accessor identity", PropertySnapshotChecks.Run),
    ("Property accessor metadata and projection", PropertyChecks.Run),
    ("Root class construction and instance field bodies", InstanceObjectChecks.Run),
    ("Signed integer remainder results and faults", IntegerArithmeticChecks.Remainder),
    ("Checked integer arithmetic results and faults", () => CheckedArithmeticChecks.Run()),
    ("Checked numeric conversions", () => CheckedConversionChecks.Run()),
    ("Signed integer division results and faults", IntegerArithmeticChecks.Division),
    ("Type visibility and projection", TypeVisibilityChecks.Run),
    ("Typed argument stores bounds and caller isolation", ArgumentStoreChecks.Run),
    ("String signatures literals locals and rejected operands", StringChecks.Run),
    ("Signed unary integer operations and boundaries", UnaryIntegerChecks.Run),
    ("Int64 signatures constants conversions and locals", Int64Checks.Run),
    ("Primitive signatures projections overloads and imports", PrimitiveSignatureChecks.Run),
    ("Branch labels typed stack joins and loop execution", FlowChecks.Run),
    ("Int32 local ownership initialization and execution", LocalChecks.Run),
    ("Opcode emission typed operands and helper equivalence", EmitChecks.Run),
    ("No-result entry points across CLI and native containers", EntryPointChecks.Run),
    ("Native library inventory and explicit static callable projections", NativeLibrarySymbolChecks.Run),
    ("Library binary profile and UInt64 bounds", LibraryBinaryChecks.Run),
    ("Expanded library byte budget", ExpandedLibraryChecks.Run),
    ("Explicit native unit value representation", UnitRepresentationChecks.Run),
    ("Existing native module transport", NativeModuleChecks.Run),
    ("Binary CBOR profile and container roundtrips", BinaryEncodingChecks.Run),
    ("Native console literal emission and bounds", ConsoleWriterChecks.Run),
    ("Runtime PE container and required execution schema", RuntimeContainerChecks.Run),
    ("Native dependency identity and snapshot ownership", NativeReaderChecks.References),
    ("Native declaration reader and reference-only projection", NativeReaderChecks.Run),
    ("Bodyless runtime internal-call authoring", InternalCallChecks.Run),
    ("Method inlining flags", InliningChecks.Run),
    ("Sealed class definitions, CLI and native facade", SealedClassChecks.Run),
    ("Consistent authored and reader type-row limits", DefinitionLimitChecks.Run),
    ("Inherited public interface implementation dispatch", InheritedInterfaceChecks.Run),
    ("Parameter array definitions, builders and CLI execution", ParameterArrayChecks.Run),
    ("Nullable annotation definitions and CLI execution", NullableAnnotationChecks.Run),
    ("Reference Object override authoring and CLI execution", ReferenceOverrideChecks.Run),
    ("Source-owned module descriptor contract", SourceModuleInfoChecks.Run),
    ("Opaque runtime type handles and type-token authoring", TypeHandleChecks.Run),
    ("Closed class family authoring and native round trip", ClosedClassChecks.Run),
    ("Class base authoring and constructor initialization", ClassBaseAuthoringChecks.Run),
    ("Class virtual and abstract slot authoring", ClassVirtualChecks.Run),
    ("Native local class base snapshots and facade identity", ClassBaseReaderChecks.Run),
    ("Native scoped external class base snapshots", ExternalClassBaseReaderChecks.Run),
    ("External fieldless class bases", () => ExternalClassBaseAuthoringChecks.Run()),
    ("Fieldless ValueType ancestry", ValueTypeBaseChecks.Run),
    ("Method category constraints", MethodCategoryConstraintChecks.Run),
    ("Method class constraints", MethodClassConstraintChecks.Run),
    ("Fieldless Enum ancestry", EnumBaseChecks.Run),
    ("Primitive ValueType ancestry", PrimitiveBaseChecks.Run),
    ("Read-only callable imports and emission", ImportedReferenceChecks.Run),
    ("CLI and native Int32 enum definitions and builders", EnumChecks.Run),
    ("Bounded library PE profile and native declaration round trip", LibraryPeProfileChecks.Run),
    ("Character core signatures and CLI code-unit preservation", CharacterSignatureChecks.Run),
    ("Primitive vector imported signatures", VectorImportChecks.Run),
    ("Imported nominal and constructed type signatures", ImportedTypeChecks.Run),
    ("Generic imported signatures and MethodSpec execution", GenericImportChecks.Run),
    ("Imported generic interface dispatch", ImportedInterfaceChecks.Run),
    ("Imported value signatures and CLR execution", ImportedValueChecks.Run),
    ("Nominal imported method signatures and CLR execution", NominalMethodImportChecks.Run),
    ("Value-type categories defaults and CLI/native projection", ValueTypeChecks.Run),
    ("Manual definitions share builder identity and writers", AuthoredDefinitionChecks.Run),
    ("Generic signature recognition and constraint rejection", CallableChecks.GenericSignatureRecognition),
    ("Producer MemberRef dependency and overload resolution", MemberReferenceChecks.ProducerReferences),
    ("Local MemberRef resolution and unsupported contracts", MemberReferenceChecks.LocalAndUnsupported),
    ("MemberRef reader bounds and parent validation", MemberReferenceChecks.Bounds),
    ("Callable declaration roundtrip and ownership", CallableChecks.RoundTrip),
    ("Callable signature recognition and opaque preservation", CallableChecks.SignatureRecognition),
    ("Callable reader resource limits", CallableChecks.Limits),
    ("Native emission and top-level functions", NativeWriterChecks.Run),
    ("Writer construction editing imports and validation", WriterChecks.Run),
    ("Resolves physical top-level and nested TypeRefs", () =>
    {
        var dependency = Read(Image("Dependency", culture: "fr"));
        var consumer = Read(Image("Consumer", references: 1, typeReferences: true));
        var resolver = new Resolver(dependency);
        var outer = consumer.MainModule.TypeReferences[0].Resolve(resolver);
        var nested = consumer.MainModule.TypeReferences[1].Resolve(resolver);
        Check(outer.Name == "Widget" && ReferenceEquals(nested.DeclaringType, outer), "physical reference resolution");
        Check(ReferenceEquals(consumer.MainModule.TypeReferences[0].Module, consumer.MainModule), "consuming scope");
        Throws<InvalidDataException>(() => consumer.MainModule.TypeReferences[0].Resolve(), "resolver required");
        Throws<InvalidDataException>(() => consumer.MainModule.TypeReferences[0].Resolve(new Resolver(null)), "not found");
    }),
    ("Rejects missing nominal type and cyclic TypeRef", () =>
    {
        var consumer = Read(Image("Consumer", references: 1, typeReferences: true, missingType: true));
        Throws<InvalidDataException>(() => consumer.MainModule.TypeReferences[0].Resolve(new Resolver(Read(Image("Dependency", culture: "fr")))), "missing or ambiguous");
        Throws<InvalidDataException>(() => Read(Image("Consumer", references: 1, typeReferences: true, cyclic: true)), "cyclic");
    }),
    ("Reads identity and AssemblyRef ownership", () =>
    {
        var consumer = Read(Image("Consumer", references: 1));
        var reference = consumer.MainModule.AssemblyReferences.Single();
        Check(reference.MetadataToken == 0x23000001 && ReferenceEquals(reference.Module, consumer.MainModule), "reference owner/token");
        Check(reference.Identity.Equals(new AssemblyIdentity("Dependency", V(), "fr")), "reference identity");
        Check(consumer.Identity.Name == consumer.Name && consumer.Identity.Version == consumer.Version, "convenience properties");
    }),
    ("Resolves only through explicit host policy", () =>
    {
        var dependency = Read(Image("Dependency", culture: "fr"));
        var reference = Read(Image("Consumer", references: 1)).MainModule.AssemblyReferences[0];
        var resolver = new Resolver(dependency);
        Check(ReferenceEquals(reference.Resolve(resolver), dependency) && resolver.Calls == 1, "resolved snapshot");
        Check(reference.Identity.Equals(resolver.Last), "requested identity");
        reference.Resolve(resolver);
        Check(resolver.Calls == 2, "no hidden resolution cache");
    }),
    ("Rejects missing and wrong-name dependencies", () =>
    {
        var reference = Read(Image("Consumer", references: 1)).MainModule.AssemblyReferences[0];
        Throws<InvalidDataException>(() => reference.Resolve(new Resolver(null)), "not found");
        Throws<InvalidDataException>(() => reference.Resolve(new Resolver(Read(Image("Wrong", culture: "fr")))), "mismatch");
        Throws<ArgumentNullException>(() => reference.Resolve(null!));
    }),
    ("Rejects version culture key and flag mismatches", () =>
    {
        var reference = Read(Image("Consumer", references: 1)).MainModule.AssemblyReferences[0];
        foreach (var bytes in new[] {
            Image("Dependency", version: new(2, 0, 0, 0), culture: "fr"),
            Image("Dependency", culture: ""),
            Image("Dependency", culture: "fr", key: EcmaKey(), flags: AssemblyFlags.PublicKey),
            Image("Dependency", culture: "fr", flags: AssemblyFlags.Retargetable)
        }) Throws<InvalidDataException>(() => reference.Resolve(new Resolver(Read(bytes))), "mismatch");
    }),
    ("Normalizes full public keys and tokens", () =>
    {
        // ECMA key golden token. This checks identity conversion, not signature authenticity.
        var dependency = Read(Image("Dependency", culture: "fr", key: EcmaKey(), flags: AssemblyFlags.PublicKey));
        Check(dependency.Identity.PublicKeyToken == "b77a5c561934e089" && dependency.Identity.Flags == 0, "ECMA golden token");
        var tokenRef = Read(Image("Consumer", references: 1, referenceKey: Convert.FromHexString("B77A5C561934E089"))).MainModule.AssemblyReferences[0];
        var fullRef = Read(Image("Consumer", references: 1, referenceKey: EcmaKey(), referenceFlags: AssemblyFlags.PublicKey)).MainModule.AssemblyReferences[0];
        Check(tokenRef.Identity.Equals(fullRef.Identity), "full-key versus token identity");
        Check(ReferenceEquals(tokenRef.Resolve(new Resolver(dependency)), dependency), "signed identity match");
    }),
    ("Identity equality is exact and hash-consistent", () =>
    {
        var first = new AssemblyIdentity("Dependency", V(), "fr", "B77A5C561934E089");
        var second = new AssemblyIdentity("Dependency", V(), "fr", "b77a5c561934e089");
        Check(first.Equals(second) && first.Equals((object)second) && first.GetHashCode() == second.GetHashCode(), "equal identities");
        Check(!first.Equals(new AssemblyIdentity("dependency", V(), "fr", first.PublicKeyToken)), "ordinal name");
        Check(!first.Equals(new AssemblyIdentity("Dependency", V(), "FR", first.PublicKeyToken)), "ordinal culture");
        Check(!first.Equals(null) && !first.Equals("other"), "foreign equality");
    }),
    ("Rejects invalid constructed identities", () =>
    {
        Throws<ArgumentException>(() => new AssemblyIdentity("", V()));
        Throws<ArgumentException>(() => new AssemblyIdentity("A", new Version(1, 0)));
        Throws<ArgumentException>(() => new AssemblyIdentity("A", V(), publicKeyToken: "zzzzzzzzzzzzzzzz"));
        Throws<ArgumentException>(() => new AssemblyIdentity("A", V(), flags: 1));
        Throws<ArgumentNullException>(() => new AssemblyIdentity(null!, V()));
    }),
    ("Rejects malformed key representations", () =>
    {
        Throws<InvalidDataException>(() => Read(Image("Consumer", references: 1, referenceKey: [1, 2, 3])), "key/token");
        Throws<InvalidDataException>(() => Read(Image("Dependency", flags: AssemblyFlags.PublicKey)), "key/token");
        Throws<InvalidDataException>(() => Read(Image("Dependency", key: [1, 2, 3])), "key/token");
    }),
    ("Enforces reference count boundary", () =>
    {
        Check(Read(Image("Consumer", references: 256)).MainModule.AssemblyReferences.Count == 256, "256 accepted");
        Throws<InvalidDataException>(() => Read(Image("Consumer", references: 257)), "too many assembly references");
    }),
    ("Identity survives input mutation and reader disposal", () =>
    {
        var bytes = Image("Consumer", references: 1);
        var assembly = Read(bytes);
        Array.Clear(bytes);
        Check(assembly.Identity.Name == "Consumer" && assembly.MainModule.AssemblyReferences[0].Identity.Culture == "fr", "owned values");
    }),
    ("Resolver exceptions retain host meaning", () =>
    {
        var reference = Read(Image("Consumer", references: 1)).MainModule.AssemblyReferences[0];
        Throws<IOException>(() => reference.Resolve(new ThrowingResolver()), "host failure");
    })
};
int failures = 0;
foreach (var (name, test) in tests)
{
    try { test(); Console.WriteLine("PASS " + name); }
    catch (Exception error) { failures++; Console.Error.WriteLine($"FAIL {name}: {error}"); }
}
Console.WriteLine($"{tests.Length - failures}/{tests.Length} C# metadata contract tests passed");
return failures == 0 ? 0 : 1;

static Version V() => new(1, 2, 3, 4);
static byte[] EcmaKey() => Convert.FromHexString("00000000000000000400000000000000");
static AssemblyDefinition Read(byte[] bytes) => AssemblyDefinition.ReadAssembly(bytes, expectedExtended: false);
static void Check(bool condition, string message) { if (!condition) throw new Exception(message); }
static void Throws<T>(Action action, string? message = null) where T : Exception
{
    try { action(); }
    catch (T error)
    {
        Check(message is null || error.Message.Contains(message, StringComparison.Ordinal), "unexpected exception reason");
        return;
    }
    throw new Exception("expected " + typeof(T).Name);
}
static byte[] Image(string name, Version? version = null, string culture = "", byte[]? key = null,
    AssemblyFlags flags = 0, int references = 0, byte[]? referenceKey = null, AssemblyFlags referenceFlags = 0, bool typeReferences = false, bool missingType = false, bool cyclic = false)
{
    var metadata = new System.Reflection.Metadata.Ecma335.MetadataBuilder();
    metadata.AddModule(0, metadata.GetOrAddString(name + ".dll"), metadata.GetOrAddGuid(Guid.NewGuid()), default, default);
    metadata.AddAssembly(metadata.GetOrAddString(name), version ?? V(), metadata.GetOrAddString(culture),
        metadata.GetOrAddBlob(key ?? []), flags, AssemblyHashAlgorithm.None);
    metadata.AddTypeDefinition(TypeAttributes.NotPublic, default, metadata.GetOrAddString("<Module>"), default,
        System.Reflection.Metadata.Ecma335.MetadataTokens.FieldDefinitionHandle(1),
        System.Reflection.Metadata.Ecma335.MetadataTokens.MethodDefinitionHandle(1));
    var widget = metadata.AddTypeDefinition(TypeAttributes.Public, metadata.GetOrAddString("Example"), metadata.GetOrAddString("Widget"), default,
        System.Reflection.Metadata.Ecma335.MetadataTokens.FieldDefinitionHandle(1), System.Reflection.Metadata.Ecma335.MetadataTokens.MethodDefinitionHandle(1));
    var nested = metadata.AddTypeDefinition(TypeAttributes.NestedPublic, default, metadata.GetOrAddString("Inner"), default,
        System.Reflection.Metadata.Ecma335.MetadataTokens.FieldDefinitionHandle(1), System.Reflection.Metadata.Ecma335.MetadataTokens.MethodDefinitionHandle(1));
    metadata.AddNestedType(nested, widget);
    if (typeReferences)
    {
        EntityHandle scope = cyclic ? System.Reflection.Metadata.Ecma335.MetadataTokens.TypeReferenceHandle(2) :
            System.Reflection.Metadata.Ecma335.MetadataTokens.AssemblyReferenceHandle(1);
        var outer = metadata.AddTypeReference(scope, metadata.GetOrAddString("Example"), metadata.GetOrAddString(missingType ? "Missing" : "Widget"));
        metadata.AddTypeReference(outer, default, metadata.GetOrAddString("Inner"));
    }
    for (int index = 0; index < references; index++)
        metadata.AddAssemblyReference(metadata.GetOrAddString(index == 0 ? "Dependency" : "Dependency" + index), V(),
            metadata.GetOrAddString("fr"), metadata.GetOrAddBlob(referenceKey ?? []), referenceFlags, default);
    var builder = new ManagedPEBuilder(new PEHeaderBuilder(fileAlignment: 4096, sectionAlignment: 4096),
        new System.Reflection.Metadata.Ecma335.MetadataRootBuilder(metadata), new BlobBuilder(), strongNameSignatureSize: 0);
    var image = new BlobBuilder();
    builder.Serialize(image);
    return image.ToArray();
}

sealed class Resolver(AssemblyDefinition? candidate) : IAssemblyResolver
{
    public int Calls { get; private set; }
    public AssemblyIdentity? Last { get; private set; }
    public AssemblyDefinition? Resolve(AssemblyIdentity identity) { Calls++; Last = identity; return candidate; }
}
sealed class ThrowingResolver : IAssemblyResolver
{
    public AssemblyDefinition? Resolve(AssemblyIdentity identity) => throw new IOException("host failure");
}
