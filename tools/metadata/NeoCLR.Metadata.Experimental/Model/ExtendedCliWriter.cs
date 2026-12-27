using System.Buffers.Binary;
using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;

namespace NeoCLR.Metadata.Experimental.Model;

public sealed partial class AssemblyBuilder
{
    /// <summary>Writes version-1 extended CLI tables, structural signatures and namespace functions.</summary>
    /// <returns>Owned PE bytes with authoritative CLI bodies and required #Nex relationships.</returns>
    /// <remarks>Explicit bounded migration path. Existing Write/WriteNativeAssembly behavior is unchanged.
    /// Supports nongeneric SByte/Byte/Int16/UInt16/Int32/UInt32/Int64/UInt64/IntPtr/UIntPtr/Single/Double/Boolean/String/tuple/scalar-or-reference-union/reference-intersection/vector-array/structural-callable/unmanaged-pointer signatures, argument loads, typed local loads/stores, constants, standard #US/ldstr literals, calls and returns.
    /// Checked add/subtract/multiply use standard .ovf/.ovf.un opcodes for matching I4, I8 and native-integer evaluation categories; neoCLR overflow remains terminal ArithmeticOverflow.
    /// Narrow integer storage signatures retain CLI I4 stack behavior; conv.i1/u1/i2/u2/i4 use standard opcodes. Integer conversion admission accepts I4/I8/native integer inputs. Int64/UInt64 storage uses I8 stack values, ldc.i8 and standard signed/unsigned operations; conv.i/conv.u retain native width and share the CLI native stack category; floating conversion admission follows the documented unchecked conversion rules below.
    /// Nominal static imports retain ordinary TypeRef-owned MemberRefs and exact dependency/signature checks; reference/value instance imports retain HASTHIS. Reference/value constructors, abstract interface instance imports, public static interface helpers (including associated property accessors), nongeneric abstract-class slots and nested owners are supported. Constructed generic owners use TypeSpec-owned MemberRefs; generic methods use MethodSpec with separate owner/method parameter scopes.
    /// Core or explicitly selected external Object signatures use CLI OBJECT and one explicit System.Object TypeRef; casts and boxing retain that root scope. Other nongeneric top-level nominal signatures retain scoped CLASS/VALUETYPE tokens; execution requires explicit dependency-set admission.
    /// Reference isinst supports local classes/interfaces, core Object and intrinsic String; local and imported ordinary struct/explicit Character targets retain boxed Object results; other imported enum/primitive and structural targets remain unsupported.
    /// Local value types support standard box/unbox.any, retaining value-copy semantics and explicit Object scope. Scoped function-result projections use the existing extended TypeSpec and specialize before execution.
    /// Static global callback binding uses ldnull/ldftn/newobj; supported receiver-bound callbacks use ldftn or ldvirtftn. Invocation uses callvirt with TypeSpec-owned members.
    /// Standard starg persists typed argument-slot replacement. Explicit runtime String owners admit existing intrinsic constructors and receiver-slot initialization.
    /// Array bodies persist standard newarr, typed ldelem/stelem and ldelema, including imported Int32 enum TypeRefs and scalar element TypeSpecs, with I4 lengths/indices. Managed element addresses retain exact element types; readonly prefixes remain outside this bounded profile.
    /// Method pointers remain confined to validated callback-construction sequences; arbitrary escaping method pointers remain unsupported.
    /// Local classes/structs retain CLI initonly instance fields and support scalar, callable and local nominal fields, including constructed generic and vector-array fields with owner-scoped arguments, constructors and methods; class bases and public virtual/override slots retain Object/ValueType ancestry.
    /// Local constructed class bases use GENERICINST TypeSpec Extends with owner-scoped arguments and existing inherited storage/dispatch.
    /// Imported class bases use scoped TypeRef or GENERICINST TypeSpec Extends with explicit base contracts; provider-owned layout, scoped type arguments, constructor chaining and virtual overrides are validated during dependency loading.
    /// Instance fields may store structural function values, including owner-scoped VAR components; callable TypeSpecs and Invoke MemberRefs retain caller-scope validation.
    /// Properties retain ordinary Property/PropertyMap/MethodSemantics rows, including supported structural signatures and indices. Init-only setters retain required IsExternalInit return modifiers; property attributes retain standard CustomAttribute ownership.
    /// Local value types, including explicitly bound scalar primitives, and imported ordinary structs/explicit Character/Int32 enums support ldobj/stobj through typed managed references; other imported primitive storage remains unsupported. Imported Int32 enums also support initobj with provider-scoped nominal identity.
    /// Canonical System.Character can designate existing runtime grapheme storage with #Nex binding kind 0x80; signatures retain nominal VALUETYPE tokens, not CLI UTF-16 Char. Imported grapheme signatures and value operands retain provider-scoped TypeRefs; execution requires the explicit provider image.
    /// Explicit parameter/return nullable annotations retain standard NullableAttribute scalar/vector payloads without changing signatures.
    /// Method generic parameters preserve local or assembly-scoped imported nongeneric class/interface bounds in standard GenericParamConstraint rows; one class and distinct interface bounds may share a parameter.
    /// Local and imported constructed value isinst operands use standard TypeSpecs and preserve boxed identity/null behavior.
    /// Open ReturnType&lt;T&gt; projections use signature tag 0x55 under required #Nex feature 0x2000 and retain generic scope.
    /// Dependent method signatures use required #Nex 0x10000 MethodDef/TypeSpec relationships, preserving abstract declarations and Object(Object[]) implementations. Materialized owner calls use typed MemberRefs; open dependent call sites remain outside the bounded profile.
    /// FunctionType generic categories use required #Nex 0x1000 GenericParam bindings; standard CLI generic flags are unchanged.
    /// Existing Value pack/test/unpack operations use required feature 0x800 and typed extension instructions; Object boxing remains separate.
    /// Terminal Fail diagnostics persist as ldstr/throw with neoCLR terminal semantics; no catchable exceptions are introduced.
    /// Unmanaged pointer casts use conv.u and a private typed local; the existing runtime pointer cast preserves address bits without dereferencing.
    /// Tuple value updates spill copies to private locals and use standard ldloca/stfld/ldloc; structural field MemberRefs retain TypeSpec owners and the updated tuple remains the result.
    /// Existing constrained interface calls use constrained. plus call/callvirt and retain the explicit implementing-type token; managed receiver and Self substitution semantics are unchanged.
    /// Top-level invariant generic classes/structs retain GenericParam rows and standard reference/value/default-constructor flags and owner-scoped VAR fields, parameters, returns and locals. Local GENERICINST signatures and field/method MemberRefs are supported, including constructed newobj/call/callvirt. Local generic interfaces retain CLI variance flags and constructed InterfaceImpl edges. Local unconstrained generic functions and direct instance calls use method GenericParam, MVAR and MethodSpec. Local generic interface calls on nongeneric owners use callvirt MethodSpec, including forwarded MVAR arguments. Imported generic globals use MemberRef-owned MethodSpec with existing namespace imports. Imported class/interface/value generic methods and constructed generic method owners use ordinary MemberRef/MethodSpec composition; value receivers retain managed addresses. Existing virtual-slot and declaration admission limits still apply. One local nongeneric class/interface bound per declaring-type parameter uses GenericParamConstraint. Default initialization uses standard initobj with local nominal TypeDef, supported nominal TypeRef or scoped TypeSpec operands; bare generic definitions and unsupported imported value storage reject.
    /// Unchecked integer conversion opcodes accept floating operands; runtime truncation, saturation and NaN-to-zero behavior is preserved.
    /// Bodyless global runtime services retain standard InternalCall implementation flags and zero RVA; runtime service binding remains exact.
    /// Existing parameter defaults retain Optional|HasDefault Param flags and Constant rows; caller argument emission and runtime arity are unchanged.
    /// Parameter arrays accept the dedicated setting or one explicit selected-core ParamArrayAttribute on the final vector parameter; both forms emit one standard marker.
    /// Type handles use standard ldtoken with local TypeDef (including generic definitions), supported imported TypeRef or structural/constructed/scoped TypeSpec operands. Raw CLI VOID is not a type-token operand.
    /// Canonical System.RuntimeTypeHandle uses binding kind 0x83 and nominal VALUETYPE signatures; external core signatures use scoped TypeRefs resolved against an explicit provider binding. Token identity and non-address semantics are unchanged.
    /// Canonical System.Void unit storage uses required binding kind 0x82 and attached nominal VALUETYPE signatures; raw CLI VOID remains no-result. Unit parameters, fields, locals, results and callable components retain inhabited values distinct from literal null.
    /// Canonical fieldless generic memory views retain an explicit required #Nex 0x200 binding; properties retain owner-scoped VAR signatures. Runtime storage/lifetime rules are unchanged.
    /// Nominal Int32/Single/Double literals retain static literal Field/Constant rows and exact floating bits without storage.
    /// Local Int32 enums retain standard System.Enum ancestry, value__ storage, literal constants and FlagsAttribute; CLI I4 stack flows adapt to nominal runtime values. Explicitly imported Int32 enums support conversions, locals, arguments and returns with provider-validated CLI I4 stack behavior. Imported Int32 enums also support box, unbox.any and isinst with scoped TypeRef operands. neoCLR retains exact enum identity for unboxing; wider enums remain outside this qualification.
    /// Supported assembly/module/TypeDef/MethodDef/nonliteral Field/Property/GenericParam/ordinary Param (including return) custom attributes retain primitive fixed/named data and local or explicitly imported Int32 enum fixed arguments in standard CustomAttribute rows; inspection does not execute constructors.
    /// Source-owned baseless Object roots and protected instance constructors retain explicit host root selection.
    /// Static classes retain Abstract|Sealed. Default ancestry and implicit base constructors retain a selected external Object root; nullable/init markers add only their required core assembly scope.
    /// Nominal interface implementations and class-reference interface calls are supported. Imported interface implementations and inherited interface edges preserve explicit dependency identity; bodyless methods and constructed base-interface arguments may use owner-bound Self. Structural TypeSpec tokens are emitted for ldtoken.
    /// Nongeneric top-level closed classes/interfaces preserve existing family semantics through required #Nex 0x400 TypeDef markers. Ordinary Abstract, Sealed, Extends and InterfaceImpl metadata is unchanged; direct children are derived from those relationships.
    /// Does not emit a legacy #Neo payload or change source-language tuple/function semantics.</remarks>
    /// <exception cref="InvalidDataException">Graph uses unsupported metadata, instructions or identities.</exception>
    public byte[] WriteExtendedCliAssembly()
    {
        if (types.Any(type => type.Definition.CallableSignature is not null))
            throw new NotSupportedException("Callable declarations require native image output.");
        if (types.Any(type => type.Definition.AssociatedTypes.Count != 0))
            throw new NotSupportedException("Associated type declarations require native image output.");
        var methods = ValidateGraph();
        var declarationModules = Definition.DeclaredModuleNames is null ? null : Definition.GetModules().Select(m => m.Name).ToArray();
        if (methods.Length == 0 && assemblyConstants.Count == 0 && types.Count == 0)
            throw new InvalidDataException("extended CLI requires declarations");
        if (Identity.Culture.Length != 0)
            throw new InvalidDataException("extended CLI requires neutral assembly culture");

        var md = new MetadataBuilder();
        var specifications = new Dictionary<BlobHandle, TypeSpecificationHandle>();
        var dependentSignatures = new List<(int Method, int Type, int Boxed)>();

        md.AddModule(0, md.GetOrAddString(Identity.Name + ".dll"), md.GetOrAddGuid(mvid), default, default);
        md.AddAssembly(md.GetOrAddString(Identity.Name), Identity.Version, default, default, 0, AssemblyHashAlgorithm.None);
        md.AddTypeDefinition(0, default, md.GetOrAddString("<Module>"), default, MetadataTokens.FieldDefinitionHandle(1), MetadataTokens.MethodDefinitionHandle(1));
        uint features = declarationModules is null ? 3u : 19u;
        foreach (var name in declarationModules ?? []) md.GetOrAddString(name);
        var assemblies = new Dictionary<AssemblyIdentity, AssemblyReferenceHandle>();
        var coreTypes = new Dictionary<(AssemblyIdentity, string), TypeReferenceHandle>();
        var nominalTypes = new Dictionary<(AssemblyIdentity, ImportedTypeReference?, string, string), (TypeReferenceHandle Handle, bool Value)>();
        TypeReferenceHandle ImportedType(ImportedTypeReference type)
        {
            var identity = type.AssemblyIdentity;
            if (identity.Name == Identity.Name || identity.Culture.Length != 0 || identity.Flags != 0 ||
                type.GenericArity > 32)
                throw new InvalidDataException($"unsupported extended nominal signature import: {identity.Name}:{type}, arity={type.GenericArity}, nested={type.DeclaringType is not null}");
            if (Equals(type, ExternalObjectRoot) ||
                (identity.Equals(CoreLibrary) && type.Namespace == "System" && type.Name == "Object" && !type.IsValueType))
                return CoreType("Object", identity);
            var key = (identity, type.DeclaringType, type.Namespace, type.Name);
            if (nominalTypes.TryGetValue(key, out var existing))
            {
                if (existing.Value != type.IsValueType) throw new InvalidDataException("conflicting imported nominal categories");
                return existing.Handle;
            }
            if (!assemblies.TryGetValue(identity, out var scope))
            {
                if (assemblies.Keys.Any(a => a.Name == identity.Name)) throw new InvalidDataException("conflicting import identities");
                scope = md.AddAssemblyReference(md.GetOrAddString(identity.Name), identity.Version,
                    default, md.GetOrAddBlob(Convert.FromHexString(identity.PublicKeyToken)), 0, default);
                assemblies.Add(identity, scope);
            }
            var referenceScope = type.DeclaringType is { } parent ? (EntityHandle)ImportedType(parent) : scope;
            var handle = md.AddTypeReference(referenceScope, md.GetOrAddString(type.Namespace), md.GetOrAddString(type.Name));
            nominalTypes.Add(key, (handle, type.IsValueType));
            return handle;
        }
        AssemblyReferenceHandle CoreScope(AssemblyIdentity identity)
        {
            if (identity.Culture.Length != 0 || identity.Flags != 0) throw new InvalidDataException("extended CLI requires neutral core identity");
            if (!assemblies.TryGetValue(identity, out var scope))
            {
                scope = md.AddAssemblyReference(md.GetOrAddString(identity.Name), identity.Version,
                    default, md.GetOrAddBlob(Convert.FromHexString(identity.PublicKeyToken)), 0, default);
                assemblies.Add(identity, scope);
            }
            return scope;
        }
        TypeReferenceHandle CoreType(string name, AssemblyIdentity? identity = null)
        {
            identity ??= CoreLibrary;
            if (identity.Name == Identity.Name)
                throw new InvalidDataException($"extended core type requires an owned declaration: System.{name}");
            if (coreTypes.TryGetValue((identity, name), out var existing)) return existing;
            var scope = CoreScope(identity);
            var handle = md.AddTypeReference(scope, md.GetOrAddString("System"), md.GetOrAddString(name));
            coreTypes.Add((identity, name), handle);
            return handle;
        }
        EntityHandle CoreNominalType(string name, AssemblyIdentity identity, string ns = "System")
        {
            if (!identity.Equals(Identity)) return CoreType(name, identity);
            var local = types.Select((type, index) => (type, index))
                .SingleOrDefault(pair => pair.type.Namespace == ns && pair.type.Name == name &&
                    pair.type.Definition.DeclaringType is null && pair.type.GenericParameterNames.Count == 0);
            if (local.type is null)
                throw new InvalidDataException($"missing owned core type: {ns}.{name}");
            return MetadataTokens.TypeDefinitionHandle(local.index + 2);
        }
        void RequireObjectScope()
        {
            if (ExternalObjectRoot is null && types.Any(type => type.IsNativeObjectRoot)) return;
            CoreType("Object", ExternalObjectRoot?.AssemblyIdentity);
        }
        void WriteAttribute(CustomAttributeDefinition attribute, int target)
        {
            attribute.ValidateContract(Definition.MainModule);
            var type = attribute.AttributeType;
            if (attribute.GetArguments().Any(a => a.Type.Primitive is not (PrimitiveType.String or PrimitiveType.Int32 or PrimitiveType.Boolean) &&
                !IsEnumSignature(a.Type) && !(CustomAttributeArgument.IsTypeDescriptor(a.Type) && a.Value is CustomAttributeTypeValue)))
                throw new InvalidDataException("extended attributes require primitive, admitted Int32 enum or supported type arguments");
            var payload = attribute.GetCliValue(CoreLibrary, value =>
            {
                if (value.Primitive is not null) CoreScope(CoreLibrary);
                else if (value.ImportedType is { } imported) ImportedType(imported);
            }, value => { features |= 32768; return TypeToken(value); });
            if (type.ExplicitScope is not { } scope || scope.Equals(Identity))
            {
                var expected = new MethodSignature(PrimitiveType.Void, attribute.GetArguments().Select(a => a.Type));
                var ownerType = type.ExplicitScope is null ? type.Resolve().Producer! :
                    types.Single(t => t.Namespace == type.Namespace && t.Name == type.Name && t.Definition.DeclaringType is null);
                var localConstructor = ownerType.Methods.Single(m => m.IsConstructor && m.Visibility == MethodVisibility.Public && m.Signature.Matches(expected));
                int index = Array.IndexOf(methods, localConstructor);
                if (index < 0) throw new InvalidDataException("attribute constructor must belong to the output assembly");
                md.AddCustomAttribute(MetadataTokens.EntityHandle(target), MetadataTokens.MethodDefinitionHandle(index + 1), md.GetOrAddBlob(payload));
                return;
            }
            if (!assemblies.TryGetValue(scope, out var assembly))
            {
                assembly = md.AddAssemblyReference(md.GetOrAddString(scope.Name), scope.Version,
                    scope.Culture.Length == 0 ? default : md.GetOrAddString(scope.Culture),
                    scope.PublicKeyToken.Length == 0 ? default : md.GetOrAddBlob(Convert.FromHexString(scope.PublicKeyToken)), (AssemblyFlags)scope.Flags, default);
                assemblies.Add(scope, assembly);
            }
            var owner = md.AddTypeReference(assembly, md.GetOrAddString(type.Namespace), md.GetOrAddString(type.Name));
            var signature = new BlobBuilder();
            signature.WriteByte(0x20);
            signature.WriteCompressedInteger(attribute.GetArguments().Count);
            signature.WriteByte(1);
            foreach (var argument in attribute.GetArguments()) Type(signature, argument.Type, false);
            var constructor = md.AddMemberReference(owner, md.GetOrAddString(".ctor"), md.GetOrAddBlob(signature));
            md.AddCustomAttribute(MetadataTokens.EntityHandle(target), constructor, md.GetOrAddBlob(payload));
        }
        foreach (var (attribute, target) in Definition.CustomAttributes.Select(a => (a, 0x20000001))
            .Concat(Definition.MainModule.CustomAttributes.Select(a => (a, 0x00000001)))
            .Concat(types.SelectMany((t, i) => t.Definition.CustomAttributes.Select(a => (a, 0x02000002 + i))))
            .Concat(methods.SelectMany((m, i) => m.Definition.CustomAttributes.Select(a => (a, 0x06000001 + i)))))
            WriteAttribute(attribute, target);
        int firstTypeMethod = functions.Count + 1;
        var namespaces = new List<(int Token, string Namespace)>();
        if (assemblyConstants.Count != 0) features |= 128;
        foreach (var constant in assemblyConstants)
        {
            var field = md.AddFieldDefinition((FieldAttributes)(0x8050 | (constant.Visibility == MethodVisibility.Public ? 6 : 3)),
                md.GetOrAddString(constant.Name), md.GetOrAddBlob(new byte[] { 6, 13 }));
            md.AddConstant(field, constant.Value);
            if (constant.Namespace.Length != 0)
            {
                md.GetOrAddString(constant.Namespace);
                namespaces.Add((MetadataTokens.GetToken(field), constant.Namespace));
            }
        }
        int firstTypeField = assemblyConstants.Count + 1;
        var fieldHandles = new Dictionary<FieldBuilder, FieldDefinitionHandle>();
        foreach (var type in types)
        {
            type.ValidateMemoryView();
            var d = type.Definition;
            bool supportedExternalBase = type.ExternalBase is { } externalBase &&
                HasClassBaseContract(externalBase);
            bool unsupportedGeneric = type.GenericParameterNames.Count != 0 &&
                (type.IsEnum || type.NativePrimitive is not null ||
                 type.NativeGrapheme || type.SpecialConstraints.Values.Any(flags => !TypeBuilder.ValidSpecialConstraintFlags(flags)));
            if (type.NativePrimitive is { } primitive && !AssemblyDefinition.PrimitiveStorageKinds.Values.Contains(primitive) ||
                unsupportedGeneric ||
                type.NativePrimitive == PrimitiveType.String && (d.IsNativePrimitiveReference || type.HasExplicitClassBase && type.LocalBase is not { IsNativeObjectRoot: true } && type.ExternalBase is not { Namespace: "System", Name: "Object" }) ||
                (type.IsInterface ? d.Attributes is not (0xa0 or 0xa1) || d.BaseType is not null ||
                    d.Fields.Count != 0 || type.Methods.Any(m => !m.IsAbstract && (!m.IsStatic || m.IsVirtual || (m.Definition.Attributes & ~(type.Properties.Any(p => p.GetMethod == m || p.SetMethod == m) ? 0x880u : 0x80u)) != 0x16))
                : (type.HasExplicitClassBase && !supportedExternalBase && (type.LocalBase is null || type.LocalBase.IsValueType || type.LocalBase.IsInterface || !types.Contains(type.LocalBase))) ||
                    (d.Attributes & ~0x10018fu) != 0 || type.Methods.Any(m => (m.IsAbstract && !type.IsAbstract) || (m.IsVirtual && (type.IsValueType ? (m.Definition.Attributes & ~0x80u) != 0x46 : (m.Definition.Attributes & ~(type.Properties.Any(p => p.GetMethod == m || p.SetMethod == m) ? 0x880u : 0x80u)) is not (0x146 or 0x46 or 0x546 or 0x446))))))
            {
                var reasons = new List<string>();
                if (unsupportedGeneric)
                {
                    if (type.SpecialConstraints.Count != 0) reasons.Add("generic special constraints");
                    if (type.IsEnum || type.NativePrimitive is not null || type.NativeGrapheme)
                        reasons.Add("generic declaration category");
                }
                if (reasons.Count == 0) reasons.Add("nominal flags, base or method contract");
                throw new InvalidDataException($"extended CLI type {type.Namespace}.{type.Name} is outside the supported nominal profile: {string.Join("; ", reasons)} (flags 0x{d.Attributes:x})");
            }
            EntityHandle baseType = type.IsInterface || type.IsNativeObjectRoot ? default : type.LocalBase is { } parentClass
                ? type.LocalBaseSignature is { GenericInstance: not null } construction
                    ? MetadataTokens.EntityHandle(TypeToken(construction))
                    : MetadataTokens.TypeDefinitionHandle(types.IndexOf(parentClass) + 2) : type.ExternalBase is { } importedBase
                ? importedBase.GenericArity == 0 ? ImportedType(importedBase) : MetadataTokens.EntityHandle(TypeToken(importedBase)) : CoreNominalType(type.IsEnum ? "Enum" : type.IsValueType ? "ValueType" : type.ExternalBase?.Name ?? "Object",
                !type.IsValueType && type.ExternalBase is null && ExternalObjectRoot is { } selectedRoot ? selectedRoot.AssemblyIdentity :
                d.BaseType?.ExplicitScope ?? throw new InvalidDataException("extended CLI requires assembly-scoped core ancestry"));
            md.AddTypeDefinition((TypeAttributes)d.Attributes, md.GetOrAddString(type.Namespace), md.GetOrAddString(type.Name),
                baseType, MetadataTokens.FieldDefinitionHandle(firstTypeField), MetadataTokens.MethodDefinitionHandle(firstTypeMethod));
            if (d.DeclaringType is { } declaring)
                md.AddNestedType(MetadataTokens.TypeDefinitionHandle(types.IndexOf(type) + 2),
                    MetadataTokens.TypeDefinitionHandle(types.IndexOf(declaring.Producer!) + 2));
            foreach (var field in type.MetadataFields)
            {
                if ((type.IsEnum || field.Definition.IsLiteral) && field.Definition.CustomAttributes.Count != 0)
                    throw new InvalidDataException("enum/literal field attributes outside extended profile");
                if (type.IsEnum || field.Definition.IsLiteral)
                {
                    var enumSignature = new BlobBuilder();
                    enumSignature.WriteByte(6); Type(enumSignature, field.FieldType, false);
                    var enumField = md.AddFieldDefinition((FieldAttributes)field.Definition.Attributes,
                        md.GetOrAddString(field.Name), md.GetOrAddBlob(enumSignature));
                    fieldHandles.Add(field, enumField);
                    if (field.Definition.IsLiteral) md.AddConstant(enumField, field.Definition.Constant);
                    firstTypeField++;
                    continue;
                }
                if ((field.FieldType.Primitive is not (PrimitiveType.Boolean or PrimitiveType.SByte or PrimitiveType.Byte or PrimitiveType.Int16 or PrimitiveType.UInt16 or PrimitiveType.Int32 or PrimitiveType.UInt32 or PrimitiveType.Int64 or PrimitiveType.UInt64 or PrimitiveType.IntPtr or PrimitiveType.UIntPtr or PrimitiveType.RuntimeTypeHandle or PrimitiveType.Single or PrimitiveType.Double or PrimitiveType.String) &&
                    (field.FieldType.ClassType is not { } referenceType || !types.Contains(referenceType)) && field.FieldType.ImportedType is null && field.FieldType.TypeParameterIndex is null && field.FieldType.FunctionSignature is null && field.FieldType.FunctionReturnOperand is null && field.FieldType.Tuple is null && field.FieldType.Composition is null && field.FieldType.GenericInstance is null && field.FieldType.ArrayElement is null && field.FieldType.PointerElement is null) || (field.Definition.Attributes & ~0x37) != 0 ||
                    field.Definition.Constant is not null)
                    throw new InvalidDataException($"extended CLI field {type.Namespace}.{type.Name}.{field.Name} requires supported scalar, callable, tuple, composition or nominal storage (flags 0x{field.Definition.Attributes:x})");
                var fieldSignature = new BlobBuilder();
                fieldSignature.WriteByte(6); Type(fieldSignature, field.FieldType, false);
                fieldHandles.Add(field, md.AddFieldDefinition((FieldAttributes)field.Definition.Attributes,
                    md.GetOrAddString(field.Name), md.GetOrAddBlob(fieldSignature)));
                foreach (var attribute in field.Definition.CustomAttributes)
                    WriteAttribute(attribute, MetadataTokens.GetToken(fieldHandles[field]));
                firstTypeField++;
            }
            firstTypeMethod += type.Methods.Count;
            if (type.IsInterface) features |= type.Methods.Count == 0 ? 8u : 72u;
        }
        // GenericParam rows sort by TypeOrMethodDef coded owner, not table kind.
        var genericOwners = types.Select((t, i) => (Owner: (i + 2) << 1, Type: (TypeBuilder?)t, Method: (MethodBuilder?)null))
            .Concat(methods.Select((m, i) => (Owner: ((i + 1) << 1) | 1, Type: (TypeBuilder?)null, Method: (MethodBuilder?)m)))
            .OrderBy(o => o.Owner);
        var functionConstraints = new List<int>();
        foreach (var owner in genericOwners)
        {
            var names = owner.Type?.GenericParameterNames ?? owner.Method!.Signature.GenericParameterNames;
            for (int parameter = 0; parameter < names.Count; parameter++)
            {
                var flags = owner.Type is { } t ? (int)t.SpecialConstraints.GetValueOrDefault(parameter) |
                    (int)(t.Definition.GenericParameterVariance?[parameter] ?? GenericVariance.Invariant) :
                    (int)owner.Method!.Definition.SpecialConstraints.GetValueOrDefault(parameter);
                bool functionConstraint = (flags & 32) != 0;
                if (functionConstraint) flags &= ~32;
                var handle = md.AddGenericParameter(owner.Type is not null
                    ? (EntityHandle)MetadataTokens.TypeDefinitionHandle(owner.Owner >> 1)
                    : MetadataTokens.MethodDefinitionHandle(owner.Owner >> 1), (GenericParameterAttributes)flags, md.GetOrAddString(names[parameter]), parameter);
                var attributes = owner.Type is { } typeOwner
                    ? typeOwner.Definition.GetGenericParameterCustomAttributes(parameter)
                    : owner.Method!.Definition.GetGenericParameterCustomAttributes(parameter);
                foreach (var attribute in attributes)
                    WriteAttribute(attribute, MetadataTokens.GetToken(handle));
                if (functionConstraint) functionConstraints.Add(MetadataTokens.GetToken(handle));
                if (owner.Type is { } boundOwner)
                    foreach (var bound in boundOwner.GenericConstraints.Where(c => c.ParameterIndex == parameter))
                        md.AddGenericParameterConstraint(handle, MetadataTokens.TypeDefinitionHandle(types.IndexOf(bound.BaseType) + 2));
                if (owner.Method is { } boundMethod)
                {
                    var bounds = boundMethod.Definition.TypeConstraints.Where(c => c.ParameterIndex == parameter).ToArray();
                    foreach (var bound in bounds)
                    {
                        if (bound.Bound.Composition is not null)
                        {
                            bool ReferenceBound(SignatureType part) => part.Composition is { } group
                                ? group.Constituents.All(ReferenceBound) : NominalAlternative(part);
                            if (!ReferenceBound(bound.Bound))
                                throw new InvalidDataException("structural method constraint requires closed nominal reference constituents");
                            md.AddGenericParameterConstraint(handle, MetadataTokens.EntityHandle(TypeToken(bound.Bound)));
                            continue;
                        }
                        if (bound.Bound.ImportedType is { IsValueType: false, GenericArity: 0 } importedBound)
                        {
                            md.AddGenericParameterConstraint(handle, ImportedType(importedBound));
                            continue;
                        }
                        if (bound.Bound.ClassType is not { IsValueType: false, IsStatic: false, GenericParameterNames.Count: 0 } nominal || !types.Contains(nominal))
                            throw new InvalidDataException("extended method constraint requires local nongeneric class/interface");
                        md.AddGenericParameterConstraint(handle, MetadataTokens.TypeDefinitionHandle(types.IndexOf(nominal) + 2));
                    }
                }
            }
        }
        var imports = new Dictionary<MethodBuilder, MemberReferenceHandle>();
        var parents = new Dictionary<int, ushort>();
        var callableMembers = new Dictionary<(SignatureType, bool), int>();
        void Namespace(int token, string ns)
        {
            if (ns.Length != 0) { md.GetOrAddString(ns); namespaces.Add((token, ns)); }
        }
        void Type(BlobBuilder blob, SignatureType type, bool allowVoid, int depth = 0, bool allowSelf = false, bool allowByReference = false)
        {
            if (depth > 32) throw new InvalidDataException("signature depth exceeds 32");
            if (type.ByReferenceElement is { } referenced)
            {
                if (!allowByReference) throw new InvalidDataException("byref is supported only in method parameters or locals");
                blob.WriteByte(0x10);
                Type(blob, referenced, false, depth + 1, allowSelf);
                return;
            }
            if (type.PointerElement is { } pointer)
            {
                blob.WriteByte(0x0f);
                if (pointer.Primitive == PrimitiveType.Void) blob.WriteByte(1);
                else Type(blob, pointer, false, depth + 1, allowSelf);
                return;
            }
            if (type.Primitive == PrimitiveType.RuntimeTypeHandle)
            {
                var owner = types.SingleOrDefault(t => t.NativePrimitive == PrimitiveType.RuntimeTypeHandle);
                blob.WriteByte(0x11);
                if (owner is not null) blob.WriteCompressedInteger((types.IndexOf(owner) + 2) << 2);
                else blob.WriteCompressedInteger((MetadataTokens.GetRowNumber(CoreType("RuntimeTypeHandle")) << 2) | 1);
                return;
            }
            if (type.MethodParameterIndex is { } methodOrdinal)
            {
                blob.WriteByte(0x1e); blob.WriteCompressedInteger(methodOrdinal); return;
            }
            if (type.TypeParameterIndex is { } ordinal)
            {
                blob.WriteByte(0x13); blob.WriteCompressedInteger(ordinal); return;
            }
            if (type.GenericInstance is { } instance)
            {
                if (!types.Contains(instance.Definition)) throw new InvalidDataException("extended GENERICINST requires a local definition");
                blob.WriteByte(0x15);
                blob.WriteByte(instance.Definition.IsValueType ? (byte)0x11 : (byte)0x12);
                blob.WriteCompressedInteger((types.IndexOf(instance.Definition) + 2) << 2);
                blob.WriteCompressedInteger(instance.TypeArguments.Count);
                foreach (var argument in instance.TypeArguments) Type(blob, argument, false, depth + 1, allowSelf);
                return;
            }
            if (type.IsSelf)
            {
                if (!allowSelf) throw new InvalidDataException("Self requires an interface owner");
                features |= 64; blob.WriteByte(0x54); return;
            }
            if (type.FunctionReturnOperand is { } resultOperand)
            {
                features |= 8192;
                blob.WriteByte(0x55);
                Type(blob, resultOperand, false, depth + 1, allowSelf);
                return;
            }
            if (type.FunctionSignature is { } function)
            {
                if (function.ParameterTypes.Count > 16 || function.OutParameters.Count != 0 ||
                    function.ParameterTypes.Any(t => t.ByReferenceElement is not null) ||
                    function.ParameterTypes.Append(function.ReturnType).Any(t => t.NestingDepth >= 16) ||
                    function.NoResult != (function.ReturnType.Primitive == PrimitiveType.Void))
                    throw new InvalidDataException("extended function requires by-value parameters and a value or no-result return");
                features |= 32;
                blob.WriteByte(0x53); blob.WriteByte(0); // structural callable + default method signature
                blob.WriteCompressedInteger(function.ParameterTypes.Count);
                Type(blob, function.ReturnType, true, depth + 1, allowSelf);
                foreach (var parameter in function.ParameterTypes) Type(blob, parameter, false, depth + 1, allowSelf);
                return;
            }
            if (type.ImportedType is { Namespace: "System", Name: "Object", GenericArity: 0, IsValueType: false, DeclaringType: null } root && (root.AssemblyIdentity.Equals(CoreLibrary) || Equals(root, ExternalObjectRoot)))
            {
                CoreType("Object", root.AssemblyIdentity); // Retain the selected root scope for the short-form signature.
                blob.WriteByte(0x1c); return;
            }
            if (type.ImportedType is { } imported)
            {
                var handle = ImportedType(imported);
                if (imported.GenericArity != imported.TypeArguments.Count)
                    throw new InvalidDataException("imported generic signature requires complete construction");
                if (imported.GenericArity != 0) blob.WriteByte(0x15);
                blob.WriteByte(imported.IsValueType ? (byte)0x11 : (byte)0x12);
                blob.WriteCompressedInteger((MetadataTokens.GetRowNumber(handle) << 2) | 1);
                if (imported.GenericArity != 0)
                {
                    blob.WriteCompressedInteger(imported.TypeArguments.Count);
                    foreach (var argument in imported.TypeArguments) Type(blob, argument, false, depth + 1, allowSelf);
                }
                return;
            }
            if (type.ClassType is { } contract && types.Contains(contract))
            {
                blob.WriteByte(contract.IsValueType ? (byte)0x11 : (byte)0x12); blob.WriteCompressedInteger((types.IndexOf(contract) + 2) << 2); return;
            }
            if (type.Composition is { Kind: ReferenceCompositionKind.Intersection } intersection)
            {
                if (intersection.Constituents.Count is < 2 or > 256 ||
                    intersection.Constituents.Any(t => !CompositionAlternative(t, intersection: true)))
                    throw new InvalidDataException("extended intersection requires scoped nominal reference types");
                features |= 8;
                blob.WriteByte(0x52); blob.WriteCompressedInteger(intersection.Constituents.Count);
                foreach (var part in intersection.Constituents) Type(blob, part, false, depth + 1, allowSelf);
                return;
            }
            if (type.ArrayElement is { } element)
            {
                blob.WriteByte(0x1d); Type(blob, element, false, depth + 1, allowSelf); return;
            }
            if (type.Primitive is PrimitiveType.SByte or PrimitiveType.Byte or PrimitiveType.Int16 or PrimitiveType.UInt16)
            {
                blob.WriteByte(type.Primitive switch
                {
                    PrimitiveType.SByte => 4,
                    PrimitiveType.Byte => 5,
                    PrimitiveType.Int16 => 6,
                    _ => 7
                });
                return;
            }
            if (type.Primitive == PrimitiveType.String) { blob.WriteByte(14); return; }
            if (type.Primitive == PrimitiveType.Boolean) { blob.WriteByte(2); return; }
            if (type.Composition is { Kind: ReferenceCompositionKind.Union } union)
            {
                if (union.Constituents.Count is < 2 or > 256) throw new InvalidDataException("union arity outside profile");
                if (union.Constituents.Any(t => !CompositionAlternative(t, intersection: false)))
                    throw new InvalidDataException("extended union profile requires primitive, scoped function or nominal alternatives");
                features |= 4;
                blob.WriteByte(0x51); blob.WriteCompressedInteger(union.Constituents.Count);
                foreach (var part in union.Constituents) Type(blob, part, false, depth + 1, allowSelf);
                return;
            }
            if (type.Primitive == PrimitiveType.Single) { blob.WriteByte(12); return; }
            if (type.Primitive == PrimitiveType.Double) { blob.WriteByte(13); return; }
            if (type.Primitive == PrimitiveType.Int64) { blob.WriteByte(10); return; }
            if (type.Primitive == PrimitiveType.UInt64) { blob.WriteByte(11); return; }
            if (type.Primitive == PrimitiveType.IntPtr) { blob.WriteByte(0x18); return; }
            if (type.Primitive == PrimitiveType.UIntPtr) { blob.WriteByte(0x19); return; }
            if (type.Primitive == PrimitiveType.UInt32) { blob.WriteByte(9); return; }
            if (type.Primitive == PrimitiveType.Int32) { blob.WriteByte(8); return; }
            if (allowVoid && type.Primitive == PrimitiveType.Void) { blob.WriteByte(1); return; }
            if (type.Tuple is not { } tuple || tuple.ElementTypes.Count is < 1 or > 256)
                throw new InvalidDataException($"extended CLI signature outside supported structural profile: {type.Primitive?.ToString() ?? type.ImportedType?.ToString() ?? type.ClassType?.Name ?? type.ToString()}");
            blob.WriteByte(0x50); blob.WriteCompressedInteger(tuple.ElementTypes.Count);
            for (int i = 0; i < tuple.ElementTypes.Count; i++)
            {
                var name = tuple.ElementNames.Count == 0 ? null : tuple.ElementNames[i];
                var utf8 = System.Text.Encoding.UTF8.GetBytes(name ?? "");
                blob.WriteCompressedInteger(utf8.Length); blob.WriteBytes(utf8);
                Type(blob, tuple.ElementTypes[i], false, depth + 1, allowSelf);
            }
        }
        bool CompositionAlternative(SignatureType type, bool intersection) =>
            type.Composition is { } nested
                ? nested.Constituents.All(t => CompositionAlternative(t, intersection || nested.Kind == ReferenceCompositionKind.Intersection))
                : !intersection && (type.Primitive is PrimitiveType.Boolean or PrimitiveType.SByte or PrimitiveType.Byte or
                    PrimitiveType.Int16 or PrimitiveType.UInt16 or PrimitiveType.Int32 or PrimitiveType.UInt32 or
                    PrimitiveType.Int64 or PrimitiveType.UInt64 or PrimitiveType.IntPtr or PrimitiveType.UIntPtr or
                    PrimitiveType.Single or PrimitiveType.Double or PrimitiveType.String || type.FunctionSignature is not null) || NominalAlternative(type, allowValue: !intersection, allowOpen: true);

        bool NominalAlternative(SignatureType type, bool allowValue = false, bool allowOpen = false)
        {
            bool nominal = type.ClassType is { IsStatic: false, GenericParameterNames.Count: 0 } local && types.Contains(local) && (allowValue || !local.IsValueType)
                || type.GenericInstance is { Definition.IsStatic: false } instance && types.Contains(instance.Definition) && (allowValue || !instance.Definition.IsValueType)
                || type.ImportedType is { } imported && (allowValue || !imported.IsValueType) && imported.GenericArity == imported.TypeArguments.Count && ReferenceEquals(imported.Owner, this);
            if (nominal)
            {
                try { type.ValidateOwner(this, allowOpen ? 32 : 0, allowOpen ? 32 : 0); } // Actual owner arity is checked at declaration/use sites.
                catch (ArgumentException error)
                { throw new InvalidDataException(allowOpen ? "extended composition requires valid nominal constituents" : "extended composition requires closed nominal constituents", error); }
            }
            return nominal;
        }

        int TypeToken(SignatureType type, bool allowSelf = false)
        {
            if (type.Primitive is null && type.GenericInstance is null && type.ImportedType is null && type.TypeParameterIndex is null && type.MethodParameterIndex is null && type.Tuple is null && type.Composition is null && type.ArrayElement is null && type.FunctionSignature is null && type.FunctionReturnOperand is null && type.PointerElement is null)
                throw new InvalidDataException($"extended type token requires a supported scalar, structural type, type parameter or local construction: {type}");
            var blob = new BlobBuilder(); Type(blob, type, false, allowSelf: allowSelf);
            var signature = md.GetOrAddBlob(blob);
            if (!specifications.TryGetValue(signature, out var handle))
            {
                if (specifications.Count >= 4096) throw new InvalidDataException("TypeSpec limit exceeded");
                handle = md.AddTypeSpecification(signature);
                specifications.Add(signature, handle);
            }
            return MetadataTokens.GetToken(handle);
        }
        int RuntimeTypeToken(SignatureType type)
        {
            if (type.ClassType is { } definition && types.Contains(definition))
                return MetadataTokens.GetToken(MetadataTokens.TypeDefinitionHandle(types.IndexOf(definition) + 2));
            if (type.ImportedType is { } imported)
            {
                if (imported.GenericArity != 0) return TypeToken(type);
                return MetadataTokens.GetToken(ImportedType(imported));
            }
            return TypeToken(type);
        }
        int interfaceEdges = 0;
        for (int i = 0; i < types.Count; i++)
            foreach (var parent in types[i].InterfaceSignatures)
            {
                if (parent.ImportedType is { } imported)
                {
                    if (++interfaceEdges > 4096)
                        throw new InvalidDataException("extended interface relationship limit exceeded");
                    var importedTarget = imported.GenericArity == 0
                        ? (EntityHandle)ImportedType(imported)
                        : MetadataTokens.EntityHandle(TypeToken(parent, allowSelf: types[i].IsInterface));
                    md.AddInterfaceImplementation(MetadataTokens.TypeDefinitionHandle(i + 2), importedTarget);
                    continue;
                }
                var contract = parent.ClassType ?? parent.GenericInstance?.Definition;
                if (contract is not { IsInterface: true } || !types.Contains(contract) || ++interfaceEdges > 4096)
                    throw new InvalidDataException("extended CLI inheritance requires bounded local interfaces");
                var target = parent.GenericInstance is null
                    ? (EntityHandle)MetadataTokens.TypeDefinitionHandle(types.IndexOf(contract) + 2)
                    : MetadataTokens.EntityHandle(TypeToken(parent, allowSelf: types[i].IsInterface));
                md.AddInterfaceImplementation(MetadataTokens.TypeDefinitionHandle(i + 2), target);
            }
        int InitializationToken(SignatureType type)
        {
            if (type.ImportedType is { } imported)
            {
                if (imported.GenericArity != 0) return TypeToken(type);
                return MetadataTokens.GetToken(ImportedType(imported));
            }
            var definition = type.ClassType ?? types.SingleOrDefault(t => t.NativePrimitive is not null && t.NativePrimitive == type.Primitive);
            if (definition is not null && types.Contains(definition))
            {
                if (definition.GenericParameterNames.Count != 0)
                    throw new InvalidDataException("initobj requires an instantiated generic owner");
                return 0x02000002 + types.IndexOf(definition);
            }
            return TypeToken(type);
        }
        var constructedFields = new Dictionary<(FieldBuilder, int), MemberReferenceHandle>();
        int FieldToken(FieldBuilder? definition, ConstructedFieldReference? construction)
        {
            definition = construction?.Definition ?? definition;
            if (definition is null || !fieldHandles.TryGetValue(definition, out var handle))
                throw new InvalidDataException("extended CLI field operation requires a local instance field");
            if (construction is null && definition.DeclaringType.GenericParameterNames.Count != 0)
                construction = definition.MakeConstructedReference(Enumerable.Range(0, definition.DeclaringType.GenericParameterNames.Count).Select(SignatureType.TypeParameter).ToArray());
            if (construction is null) return MetadataTokens.GetToken(handle);
            int owner = TypeToken(construction.DeclaringType);
            var key = (definition, owner);
            if (!constructedFields.TryGetValue(key, out var member))
            {
                var signature = new BlobBuilder(); signature.WriteByte(6); Type(signature, definition.FieldType, false);
                member = md.AddMemberReference(MetadataTokens.EntityHandle(owner), md.GetOrAddString(definition.Name), md.GetOrAddBlob(signature));
                constructedFields.Add(key, member);
            }
            return MetadataTokens.GetToken(member);
        }
        var importedFieldMembers = new Dictionary<(ImportedFieldReference, int), MemberReferenceHandle>();
        int ImportedFieldToken(ImportedFieldReference field, ImportedConstructedFieldReference? construction)
        {
            int owner = construction is null ? MetadataTokens.GetToken(ImportedType(field.DeclaringType)) : TypeToken((SignatureType)construction.DeclaringType);
            var key = (field, owner);
            if (!importedFieldMembers.TryGetValue(key, out var member))
            {
                var signature = new BlobBuilder();
                signature.WriteByte(6);
                Type(signature, field.FieldType, false);
                member = md.AddMemberReference(MetadataTokens.EntityHandle(owner), md.GetOrAddString(field.Name), md.GetOrAddBlob(signature));
                importedFieldMembers.Add(key, member);
            }
            return MetadataTokens.GetToken(member);
        }
        EntityHandle initMarker = default;
        BlobHandle Signature(MethodBuilder method)
        {
            var physical = method.Signature.TransportSignature;
            if (method.Signature.IsDependent)
            {
                if (method.IsConstructor || method.IsTypeInitializer || method.IsAbstract != (method.Signature.InteropObjectType is null))
                    throw new InvalidDataException("dependent signature requires abstract declaration or boxed implementation");
                features |= 65536;
                dependentSignatures.Add((0x06000001 + Array.IndexOf(methods, method), TypeToken(method.Signature.FunctionType), method.Signature.InteropObjectType is null ? 0 : 1));
            }
            bool contract = method.DeclaringType is { IsInterface: true } && method.IsAbstract;
            if ((!contract && method.DeclaringType is null && !method.IsStatic) || method.Signature.GenericParameterNames.Count > 32 ||
                method.ParameterCount > 256 ||
                (method.Name.Contains('.') && !method.IsConstructor && !method.IsTypeInitializer && method.Definition.ExplicitInterfaceImplementations.Count == 0) || (physical.ReturnType.Primitive == PrimitiveType.Void && !physical.NoResult)) throw new InvalidDataException($"extended CLI requires supported globals, nominal methods or bodyless interface contracts: {method.DeclaringType?.Namespace}.{method.DeclaringType?.Name}.{method.Name} (dependent={method.Signature.IsDependent}, out={physical.OutParameters.Count}, parameters={method.ParameterCount}, noResult={physical.NoResult})");
            var blob = new BlobBuilder();
            int arity = method.Signature.GenericParameterNames.Count;
            blob.WriteByte((byte)((method.IsStatic ? 0 : 0x20) | (arity == 0 ? 0 : 0x10)));
            if (arity != 0) blob.WriteCompressedInteger(arity);
            blob.WriteCompressedInteger(method.ParameterCount);
            if (method.IsInitOnlySetter)
            {
                if (initMarker.IsNil)
                {
                    initMarker = CoreLibrary.Equals(Identity)
                        ? CoreNominalType("IsExternalInit", CoreLibrary, "System.Runtime.CompilerServices")
                        : md.AddTypeReference(CoreScope(CoreLibrary), md.GetOrAddString("System.Runtime.CompilerServices"), md.GetOrAddString("IsExternalInit"));
                }
                blob.WriteByte(0x1f);
                blob.WriteCompressedInteger((MetadataTokens.GetRowNumber(initMarker) << 2) | (initMarker.Kind == HandleKind.TypeReference ? 1 : 0));
            }
            Type(blob, physical.ReturnType, true, allowSelf: contract);
            foreach (var type in physical.ParameterTypes) Type(blob, type, false, allowSelf: contract, allowByReference: true);
            return md.GetOrAddBlob(blob);
        }
        var constructedMethods = new Dictionary<(MethodBuilder, int), MemberReferenceHandle>();
        var constructedMethodSpecs = new Dictionary<(MemberReferenceHandle, BlobHandle), MethodSpecificationHandle>();
        int ConstructedTarget(ConstructedMethodReference reference)
        {
            var definition = reference.Definition;
            SignatureType ownerType;
            if (methods.Contains(definition))
                ownerType = definition.DeclaringType!.MakeGenericInstance(reference.DeclaringTypeArguments.ToArray());
            else
            {
                var imported = authoredCallableReferences.Concat(importedReferences.Values).SingleOrDefault(r => ReferenceEquals(r.Target, definition));
                if (imported?.DeclaringReference is not { } declaring)
                    throw new InvalidDataException("extended constructed method requires an imported declaration");
                ownerType = declaring.MakeGenericInstance(reference.DeclaringTypeArguments.ToArray());
            }
            int owner = TypeToken(ownerType);
            var key = (definition, owner);
            if (!constructedMethods.TryGetValue(key, out var member))
            {
                BlobHandle memberSignature;
                if (definition.Signature.IsDependent)
                {
                    var materialized = reference.Signature;
                    if (materialized.IsDependent || definition.Signature.GenericParameterNames.Count != 0)
                        throw new InvalidDataException("dependent member requires a materialized owner signature");
                    var shape = new BlobBuilder();
                    shape.WriteByte((byte)(definition.IsStatic ? 0 : 0x20));
                    shape.WriteCompressedInteger(materialized.ParameterTypes.Count);
                    Type(shape, materialized.ReturnType, true);
                    foreach (var parameter in materialized.ParameterTypes) Type(shape, parameter, false, allowByReference: true);
                    memberSignature = md.GetOrAddBlob(shape);
                }
                else memberSignature = Signature(definition);
                member = md.AddMemberReference(MetadataTokens.EntityHandle(owner), md.GetOrAddString(definition.CliName), memberSignature);
                constructedMethods.Add(key, member);
            }
            if (reference.MethodArguments.Count == 0) return MetadataTokens.GetToken(member);
            var arguments = new BlobBuilder(); arguments.WriteByte(0x0a);
            arguments.WriteCompressedInteger(reference.MethodArguments.Count);
            foreach (var argument in reference.MethodArguments) Type(arguments, argument, false);
            var specKey = (member, md.GetOrAddBlob(arguments));
            if (!constructedMethodSpecs.TryGetValue(specKey, out var specification))
            {
                specification = md.AddMethodSpecification(member, specKey.Item2);
                constructedMethodSpecs.Add(specKey, specification);
            }
            return MetadataTokens.GetToken(specification);
        }
        int Target(MethodBuilder target)
        {
            int local = Array.IndexOf(methods, target);
            if (local >= 0) return 0x06000001 + local;
            if (target.IsConstructor && target.DeclaringType is { Namespace: "System", Name: "Object" or "Attribute" } &&
                target.Assembly.Identity.Equals(CoreLibrary) && target.ParameterCount == 0)
                return MetadataTokens.GetToken(md.AddMemberReference(CoreType(target.DeclaringType.Name), md.GetOrAddString(".ctor"), md.GetOrAddBlob(new byte[] { 0x20, 0, 1 })));
            if (target.DeclaringType is { } declaring &&
                ((declaring.IsInterface && (target.IsAbstract ? target.IsStatic : !target.IsStatic || target.IsVirtual)) ||
                 declaring.GenericParameterNames.Count != 0))
                throw new InvalidDataException($"extended CLI import {target.Assembly.Identity.Name}:{declaring.Namespace}.{declaring.Name}::{target.Name} requires unsupported static-interface/generic ownership");
            if (imports.TryGetValue(target, out var existing)) return MetadataTokens.GetToken(existing);
            var identity = target.Assembly.Identity;
            if (identity.Name == Identity.Name || identity.Culture.Length != 0 || identity.Flags != 0 || imports.Count >= 4096)
                throw new InvalidDataException("invalid extended function import");
            if (!assemblies.TryGetValue(identity, out var assembly))
            {
                if (assemblies.Keys.Any(a => a.Name == identity.Name)) throw new InvalidDataException("conflicting import identities");
                assembly = md.AddAssemblyReference(md.GetOrAddString(identity.Name), identity.Version, default,
                    md.GetOrAddBlob(Convert.FromHexString(identity.PublicKeyToken)), 0, default);
                assemblies.Add(identity, assembly);
            }
            if (target.DeclaringType is { } owner)
            {
                var importedOwner = authoredCallableReferences.Concat(importedReferences.Values)
                    .FirstOrDefault(reference => ReferenceEquals(reference.Target, target))?.DeclaringReference;
                if (owner.Definition.DeclaringType is not null && importedOwner is null)
                    throw new InvalidDataException("nested member requires an imported declaring reference");
                var type = importedOwner is null
                    ? md.AddTypeReference(assembly, md.GetOrAddString(owner.Namespace), md.GetOrAddString(owner.Name))
                    : ImportedType(importedOwner);
                var nominal = md.AddMemberReference(type, md.GetOrAddString(target.Name), Signature(target));
                imports.Add(target, nominal);
                return MetadataTokens.GetToken(nominal);
            }
            // SRM does not encode our reserved MemberRefParent tag. Patch only this
            // coded index after ordinary table emission; no definition is duplicated.
            var member = md.AddMemberReference(MetadataTokens.TypeDefinitionHandle(1), md.GetOrAddString(target.Name), Signature(target));
            imports.Add(target, member);
            parents.Add(MetadataTokens.GetRowNumber(member) - 1, checked((ushort)((MetadataTokens.GetRowNumber(assembly) << 3) | 5)));
            Namespace(MetadataTokens.GetToken(member), target.Namespace);
            return MetadataTokens.GetToken(member);
        }
        var methodSpecs = new Dictionary<(MethodBuilder Definition, BlobHandle Arguments), MethodSpecificationHandle>();
        int GenericTarget(GenericMethodInstance method)
        {
            if (method.Definition.DeclaringType?.GenericParameterNames.Count > 0)
                throw new InvalidDataException("generic owner requires a constructed method reference");
            var blob = new BlobBuilder(); blob.WriteByte(0x0a); blob.WriteCompressedInteger(method.TypeArguments.Count);
            foreach (var argument in method.TypeArguments) Type(blob, argument, false);
            var key = (method.Definition, md.GetOrAddBlob(blob));
            if (!methodSpecs.TryGetValue(key, out var handle))
            {
                handle = md.AddMethodSpecification(MetadataTokens.EntityHandle(Target(method.Definition)), key.Item2);
                methodSpecs.Add(key, handle);
            }
            return MetadataTokens.GetToken(handle);
        }
        int CallableMember(SignatureType type, bool constructor)
        {
            if (callableMembers.TryGetValue((type, constructor), out var token)) return token;
            var owner = MetadataTokens.TypeSpecificationHandle(TypeToken(type) & 0xffffff);
            var shape = type.FunctionSignature ?? throw new InvalidDataException("requires function shape");
            var blob = new BlobBuilder();
            blob.WriteByte(0x20); // HASTHIS, default calling convention
            if (constructor) blob.WriteBytes(new byte[] { 2, 1, 0x1c, 0x18 }); // void .ctor(object, native int)
            else
            {
                blob.WriteCompressedInteger(shape.ParameterTypes.Count);
                Type(blob, shape.ReturnType, true);
                foreach (var parameter in shape.ParameterTypes) Type(blob, parameter, false);
            }
            token = MetadataTokens.GetToken(md.AddMemberReference(owner, md.GetOrAddString(constructor ? ".ctor" : "Invoke"), md.GetOrAddBlob(blob)));
            callableMembers.Add((type, constructor), token);
            return token;
        }
        var tupleFields = new Dictionary<(SignatureType, int), int>();
        int TupleField(SignatureType type, int index)
        {
            if (tupleFields.TryGetValue((type, index), out var token)) return token;
            var tuple = type.Tuple ?? throw new InvalidDataException("tuple field requires tuple owner");
            if (index < 0 || index >= tuple.ElementTypes.Count) throw new InvalidDataException("tuple field index outside arity");
            var signature = new BlobBuilder();
            signature.WriteByte(6);
            Type(signature, tuple.ElementTypes[index], false);
            token = MetadataTokens.GetToken(md.AddMemberReference(
                MetadataTokens.TypeSpecificationHandle(TypeToken(type) & 0xffffff),
                md.GetOrAddString($"Item{index + 1}"), md.GetOrAddBlob(signature)));
            tupleFields.Add((type, index), token);
            return token;
        }
        var tupleConstructors = new Dictionary<SignatureType, int>();
        int TupleConstructor(SignatureType type)
        {
            if (tupleConstructors.TryGetValue(type, out var token)) return token;
            var tuple = type.Tuple ?? throw new InvalidDataException("tuple constructor requires tuple owner");
            var signature = new BlobBuilder();
            signature.WriteByte(0x20); // HASTHIS, default calling convention
            signature.WriteCompressedInteger(tuple.ElementTypes.Count);
            signature.WriteByte(1); // void
            foreach (var element in tuple.ElementTypes) Type(signature, element, false);
            token = MetadataTokens.GetToken(md.AddMemberReference(
                MetadataTokens.TypeSpecificationHandle(TypeToken(type) & 0xffffff),
                md.GetOrAddString(".ctor"), md.GetOrAddBlob(signature)));
            tupleConstructors.Add(type, token);
            return token;
        }
        var bodies = new BlobBuilder();
        var encoder = new MethodBodyStreamEncoder(bodies);
        int bodyBytes = 0;
        int parameterCount = 0;
        TypeReferenceHandle nullableMarker = default;
        var nullableConstructors = new Dictionary<bool, EntityHandle>();
        EntityHandle parameterArrayConstructor = default;
        EntityHandle OwnedMarkerConstructor(string ns, string name, byte[] signature)
        {
            var constructor = methods.SingleOrDefault(method => method.IsConstructor &&
                method.DeclaringType is { } owner && owner.Namespace == ns && owner.Name == name &&
                owner.Definition.DeclaringType is null && owner.GenericParameterNames.Count == 0 &&
                Signature(method).Equals(md.GetOrAddBlob(signature)));
            if (constructor is null || constructor.Visibility != MethodVisibility.Public)
                throw new InvalidDataException($"missing public owned marker constructor: {ns}.{name}");
            return MetadataTokens.EntityHandle(Target(constructor));
        }
        int? ParameterArrayPosition(MethodBuilder method)
        {
            int? position = method.Definition.ParameterArrayIndex;
            foreach (var (index, attributes) in method.Definition.ParameterAttributes)
            {
                var markers = attributes.Where(a => a.AttributeType.Namespace == "System" && a.AttributeType.Name == "ParamArrayAttribute").ToArray();
                if (markers.Length == 0) continue;
                if (markers.Length != 1)
                    throw new InvalidDataException("extended parameter attributes require one canonical ParamArrayAttribute");
                var attribute = markers[0];
                var type = attribute.AttributeType;
                if (type.Namespace != "System" || type.Name != "ParamArrayAttribute" ||
                    !(type.ExplicitScope ?? type.Module.Assembly.Identity).Equals(CoreLibrary) ||
                    !attribute.GetValue().SequenceEqual(new byte[] { 1, 0, 0, 0 }))
                    throw new InvalidDataException("extended parameter attributes require the selected core ParamArrayAttribute marker");
                attribute.ValidateContract(Definition.MainModule);
                if (index != method.ParameterCount - 1 || method.Signature.ParameterTypes[index].ArrayElement is null ||
                    position is { } existing && existing != index)
                    throw new InvalidDataException("parameter array requires the final by-value vector parameter");
                position = index;
            }
            return position;
        }
        void DeclareMethod(MethodBuilder method, BlobHandle signature, int rva)
        {
            var parameterArrayPosition = ParameterArrayPosition(method);
            var firstParameter = MetadataTokens.ParameterHandle(parameterCount + 1);
            var positions = method.Definition.ParameterNames.Keys
                .Concat(method.Definition.NullableAnnotations.Keys)
                .Concat(method.Definition.ParameterDefaults.Keys)
                .Concat(method.Definition.ParameterAttributes.Where(p => p.Value.Count != 0).Select(p => p.Key))
                .Concat(method.Definition.ReturnCustomAttributes.Count != 0 ? new[] { -1 } : Array.Empty<int>())
                .Concat(method.Signature.TransportSignature.OutParameters)
                .Concat(parameterArrayPosition is { } arrayIndex ? new[] { arrayIndex } : Array.Empty<int>());
            foreach (int position in positions.Distinct().Order())
            {
                if (++parameterCount > 4096) throw new InvalidDataException("Param table limit exceeded");
                bool hasDefault = method.Definition.ParameterDefaults.TryGetValue(position, out var defaultValue);
                var parameter = md.AddParameter((hasDefault ? ParameterAttributes.Optional | ParameterAttributes.HasDefault : 0) | (method.Signature.TransportSignature.OutParameters.Contains(position) ? ParameterAttributes.Out : 0), md.GetOrAddString(method.Definition.ParameterNames.GetValueOrDefault(position, "")), position + 1);
                if (hasDefault) md.AddConstant(parameter, defaultValue!.Value);
                foreach (var attribute in position < 0 ? method.Definition.ReturnCustomAttributes : method.Definition.GetParameterCustomAttributes(position))
                    if (position < 0 || attribute.AttributeType.Namespace != "System" || attribute.AttributeType.Name != "ParamArrayAttribute")
                        WriteAttribute(attribute, MetadataTokens.GetToken(parameter));
                if (parameterArrayPosition == position)
                {
                    if (parameterArrayConstructor.IsNil)
                    {
                        if (CoreLibrary.Equals(Identity))
                            parameterArrayConstructor = OwnedMarkerConstructor("System", "ParamArrayAttribute", new byte[] { 0x20, 0, 1 });
                        else
                        {
                            var marker = md.AddTypeReference(CoreScope(CoreLibrary), md.GetOrAddString("System"), md.GetOrAddString("ParamArrayAttribute"));
                            parameterArrayConstructor = md.AddMemberReference(marker, md.GetOrAddString(".ctor"), md.GetOrAddBlob(new byte[] { 0x20, 0, 1 }));
                        }
                    }
                    md.AddCustomAttribute(parameter, parameterArrayConstructor, md.GetOrAddBlob(new byte[] { 1, 0, 0, 0 }));
                }
                if (method.Definition.NullableAnnotations.TryGetValue(position, out var annotation))
                {

                    var signatureBytes = annotation.IsUniform ? new byte[] { 0x20, 1, 1, 5 } : new byte[] { 0x20, 1, 1, 0x1d, 5 };
                    if (!nullableConstructors.TryGetValue(annotation.IsUniform, out var constructor))
                    {
                        if (CoreLibrary.Equals(Identity))
                            constructor = OwnedMarkerConstructor("System.Runtime.CompilerServices", "NullableAttribute", signatureBytes);
                        else
                        {
                            if (nullableMarker.IsNil) nullableMarker = md.AddTypeReference(CoreScope(CoreLibrary), md.GetOrAddString("System.Runtime.CompilerServices"), md.GetOrAddString("NullableAttribute"));
                            constructor = md.AddMemberReference(nullableMarker, md.GetOrAddString(".ctor"), md.GetOrAddBlob(signatureBytes));
                        }
                        nullableConstructors.Add(annotation.IsUniform, constructor);
                    }
                    var payload = new BlobBuilder(); payload.WriteUInt16(1);
                    if (!annotation.IsUniform) payload.WriteInt32(annotation.Flags.Count);
                    foreach (byte flag in annotation.Flags) payload.WriteByte(flag);
                    payload.WriteUInt16(0);
                    md.AddCustomAttribute(parameter, constructor, md.GetOrAddBlob(payload));
                }
            }
            var handle = md.AddMethodDefinition(method.DeclaringType is null ? MethodAttributes.Static | MethodAttributes.HideBySig |
                (method.Visibility == MethodVisibility.Public ? MethodAttributes.Public : MethodAttributes.Assembly) : (MethodAttributes)method.Definition.Attributes,
                (MethodImplAttributes)method.Definition.ImplementationAttributes, md.GetOrAddString(method.Name), signature, rva, firstParameter);
            if (method.DeclaringType is null) Namespace(MetadataTokens.GetToken(handle), method.Namespace);
        }
        foreach (var method in methods)
        {
            if (method.Locals.Count > 256 || method.Definition.ImplementationAttributes is not (0 or 0x1000) ||
                method.Definition.SpecialConstraints.Values.Any(flags => !TypeBuilder.ValidSpecialConstraintFlags(flags)))
            {
                var unsupported = new List<string>();
                if (method.Locals.Count > 256) unsupported.Add("local count exceeds 256");
                if (method.Definition.ImplementationAttributes is not (0 or 0x1000)) unsupported.Add("implementation flags");
                if (method.Definition.SpecialConstraints.Values.Any(flags => !TypeBuilder.ValidSpecialConstraintFlags(flags))) unsupported.Add("generic category constraints");
                string owner = method.DeclaringType is { } declaring
                    ? string.Join(".", new[] { declaring.Namespace, declaring.Name }.Where(part => part.Length != 0))
                    : method.Namespace;
                string name = owner.Length == 0 ? method.Name : owner + "." + method.Name;
                throw new InvalidDataException($"extended CLI method metadata outside profile: {name} ({string.Join(", ", unsupported)})");
            }
            var signature = Signature(method);
            if (method.Definition.ImplementationAttributes == 0x1000)
            {
                if (method.DeclaringType is not null || !method.IsStatic || method.IsAbstract || method.Definition.Body.Instructions.Count != 0 || method.Locals.Count != 0)
                    throw new InvalidDataException("internal call requires a bodyless global function");
                DeclareMethod(method, signature, -1);
                continue;
            }
            if (method.IsAbstract) { DeclareMethod(method, signature, -1); continue; }
            var code = new BlobBuilder();
            if (method.IsConstructor && !method.DeclaringType!.IsValueType && !method.DeclaringType.HasExplicitClassBase && !method.DeclaringType.IsNativeObjectRoot)
            {
                var rootIdentity = ExternalObjectRoot?.AssemblyIdentity ?? CoreLibrary;
                EntityHandle constructor;
                if (rootIdentity.Equals(Identity))
                {
                    var rootConstructor = methods.SingleOrDefault(candidate =>
                        candidate.DeclaringType is { IsNativeObjectRoot: true } &&
                        candidate.IsConstructor && candidate.ParameterCount == 0);
                    if (rootConstructor is null)
                        throw new InvalidDataException("missing owned Object parameterless constructor");
                    constructor = MetadataTokens.EntityHandle(Target(rootConstructor));
                }
                else
                    constructor = md.AddMemberReference(CoreType("Object", rootIdentity), md.GetOrAddString(".ctor"), md.GetOrAddBlob(new byte[] { 0x20, 0, 1 }));
                code.WriteByte(0x02);
                code.WriteByte(0x28); code.WriteInt32(MetadataTokens.GetToken(constructor));
            }
            var persistedLocals = method.Locals.Select(local => local.SignatureType).ToList();
            var pointerCastLocals = new Dictionary<SignatureType, int>();
            var tupleStoreLocals = new Dictionary<(SignatureType, int), (int Tuple, int Element)>();
            var branches = new List<(int Operand, int Label, int Base)>();
            var labels = new Dictionary<int, int>();
            var localUses = method.Instructions.Where(i => i.Op is "local.address" or "local.load" or "local.store")
                .GroupBy(i => i.Value).ToDictionary(g => g.Key, g => g.Count());
            for (var instructionIndex = 0; instructionIndex < method.Instructions.Count; instructionIndex++)
            {
                var op = method.Instructions[instructionIndex];
                // LoadDefault(reference) uses a private address/init/load sequence
                // in the authoring graph; standard CLI persists its null as ldnull.
                if (op.Op == "local.address" && localUses[op.Value] == 2 && instructionIndex + 2 < method.Instructions.Count &&
                    method.Instructions[instructionIndex + 1] is { Op: "local.initialize", Type: { } initializedType } &&
                    method.Instructions[instructionIndex + 2] is { Op: "local.load" } load && load.Value == op.Value &&
                    MethodBuilder.IsReferenceSignature(initializedType) && initializedType.Composition?.Kind != ReferenceCompositionKind.Union &&
                    method.Locals[op.Value].SignatureType == initializedType)
                {
                    code.WriteByte(0x14); instructionIndex += 2; continue;
                }
                // Only adjacent operations can fuse: a label between them may be a branch entry.
                if (op.Op is "equal" or "less" or "greater" or "less.unordered" or "greater.unordered" && instructionIndex + 1 < method.Instructions.Count)
                {
                    var next = method.Instructions[instructionIndex + 1];
                    if (next.Op is "branch.true" or "branch.false" && method.FloatingComparisons.TryGetValue(instructionIndex, out var floating))
                    {
                        var whenTrue = next.Op == "branch.true";
                        code.WriteByte(op.Op switch
                        {
                            "equal" => whenTrue ? (byte)0x3b : (byte)0x40,
                            "less" => whenTrue ? (byte)0x3f : floating ? (byte)0x41 : (byte)0x3c,
                            "less.unordered" => whenTrue ? (byte)0x44 : floating ? (byte)0x3c : (byte)0x41,
                            "greater.unordered" => whenTrue ? (byte)0x42 : floating ? (byte)0x3e : (byte)0x43,
                            _ => whenTrue ? (byte)0x3d : floating ? (byte)0x43 : (byte)0x3e,
                        });
                        branches.Add((code.Count, next.Value, code.Count + 4));
                        code.WriteInt32(0);
                        instructionIndex++;
                        continue;
                    }
                }
                switch (op.Op)
                {
                    case "enum.from":
                    case "enum.to":
                        // CLI enum values already have their underlying I4 stack category.
                        if (!(op.Type!.ClassType is { IsEnum: true } enumType && types.Contains(enumType)) &&
                            !(op.Type.ImportedType is { } importedEnum && enumReferences.Contains(importedEnum)))
                            throw new InvalidDataException("extended enum conversions require a local or explicitly imported Int32 enum");
                        break;
                    case "object.load":
                    case "object.store":
                        code.WriteByte(op.Op == "object.load" ? (byte)0x71 : (byte)0x81);
                        code.WriteInt32(InitializationToken(op.Type!));
                        break;
                    case "tuple.new":
                        code.WriteByte(0x73); code.WriteInt32(TupleConstructor(op.Type!)); break;
                    case "pointer.cast":
                        if (!pointerCastLocals.TryGetValue(op.Type!, out var pointerLocal))
                        {
                            if (persistedLocals.Count >= 4096) throw new InvalidDataException("pointer cast local budget exceeded");
                            pointerLocal = persistedLocals.Count;
                            persistedLocals.Add(op.Type!);
                            pointerCastLocals.Add(op.Type!, pointerLocal);
                        }
                        code.WriteByte(0xe0);
                        code.WriteByte(0xfe); code.WriteByte(0x0e); code.WriteUInt16((ushort)pointerLocal);
                        code.WriteByte(0xfe); code.WriteByte(0x0c); code.WriteUInt16((ushort)pointerLocal);
                        break;
                    case "tuple.store":
                        var tupleKey = (op.Type!, op.Value);
                        if (!tupleStoreLocals.TryGetValue(tupleKey, out var temporary))
                        {
                            if (persistedLocals.Count > 4094) throw new InvalidDataException("tuple store local budget exceeded");
                            temporary = (persistedLocals.Count, persistedLocals.Count + 1);
                            persistedLocals.Add(op.Type!);
                            persistedLocals.Add(op.Type!.Tuple!.ElementTypes[op.Value]);
                            tupleStoreLocals.Add(tupleKey, temporary);
                        }
                        code.WriteByte(0xfe); code.WriteByte(0x0e); code.WriteUInt16((ushort)temporary.Element);
                        code.WriteByte(0xfe); code.WriteByte(0x0e); code.WriteUInt16((ushort)temporary.Tuple);
                        code.WriteByte(0xfe); code.WriteByte(0x0d); code.WriteUInt16((ushort)temporary.Tuple);
                        code.WriteByte(0xfe); code.WriteByte(0x0c); code.WriteUInt16((ushort)temporary.Element);
                        code.WriteByte(0x7d); code.WriteInt32(TupleField(op.Type!, op.Value));
                        code.WriteByte(0xfe); code.WriteByte(0x0c); code.WriteUInt16((ushort)temporary.Tuple);
                        break;
                    case "tuple.load":
                        code.WriteByte(0x7b);
                        code.WriteInt32(TupleField(op.Type!, op.Value));
                        break;
                    case "convertSingle": code.WriteByte(0x6b); break;
                    case "convertDouble": code.WriteByte(0x6c); break;
                    case "convertUnsignedDouble": code.WriteByte(0x76); break;
                    case "convert64": code.WriteByte(0x6a); break;
                    case "convertUInt64": code.WriteByte(0x6e); break;
                    case "convertIntPtr": code.WriteByte(0xd3); break;
                    case "convertUIntPtr": code.WriteByte(0xe0); break;
                    case "convert32": code.WriteByte(0x69); break;
                    case "convertUInt32": code.WriteByte(0x6d); break;
                    case "convert.checked.i1": code.WriteByte(0xb3); break;
                    case "convert.checked.u1": code.WriteByte(0xb4); break;
                    case "convert.checked.i2": code.WriteByte(0xb5); break;
                    case "convert.checked.u2": code.WriteByte(0xb6); break;
                    case "convert.checked.i4": code.WriteByte(0xb7); break;
                    case "convert.checked.u4": code.WriteByte(0xb8); break;
                    case "convert.checked.i8": code.WriteByte(0xb9); break;
                    case "convert.checked.u8": code.WriteByte(0xba); break;
                    case "convert.checked.i": code.WriteByte(0xd4); break;
                    case "convert.checked.u": code.WriteByte(0xd5); break;
                    case "convert.checked.i1.un": code.WriteByte(0x82); break;
                    case "convert.checked.u1.un": code.WriteByte(0x86); break;
                    case "convert.checked.i2.un": code.WriteByte(0x83); break;
                    case "convert.checked.u2.un": code.WriteByte(0x87); break;
                    case "convert.checked.i4.un": code.WriteByte(0x84); break;
                    case "convert.checked.u4.un": code.WriteByte(0x88); break;
                    case "convert.checked.i8.un": code.WriteByte(0x85); break;
                    case "convert.checked.u8.un": code.WriteByte(0x89); break;
                    case "convert.checked.i.un": code.WriteByte(0x8a); break;
                    case "convert.checked.u.un": code.WriteByte(0x8b); break;
                    case "convertSByte": code.WriteByte(0x67); break;
                    case "convertByte": code.WriteByte(0xd2); break;
                    case "convertInt16": code.WriteByte(0x68); break;
                    case "convertUInt16": code.WriteByte(0xd1); break;
                    case "string": code.WriteByte(0x72); code.WriteInt32(MetadataTokens.GetToken(md.GetOrAddUserString(op.Text!))); break;
                    case "constantSingle": code.WriteByte(0x22); code.WriteInt32(op.Value); break;
                    case "constant64": code.WriteByte(0x21); code.WriteInt64(op.LongValue); break;
                    case "constantDouble": code.WriteByte(0x23); code.WriteInt64(op.LongValue); break;
                    case "label": labels.Add(op.Value, code.Count); break;
                    case "switch":
                        code.WriteByte(0x45); code.WriteInt32(op.Labels!.Length);
                        var switchBase = code.Count + 4 * op.Labels.Length;
                        foreach (var label in op.Labels) { branches.Add((code.Count, label, switchBase)); code.WriteInt32(0); }
                        break;
                    case "finally.end": code.WriteByte(0xdc); break;
                    case "finally.leave":
                    case "branch":
                    case "branch.true":
                    case "branch.false":
                        code.WriteByte(op.Op == "finally.leave" ? (byte)0xdd : op.Op == "branch" ? (byte)0x38 : op.Op == "branch.true" ? (byte)0x3a : (byte)0x39);
                        branches.Add((code.Count, op.Value, code.Count + 4));
                        code.WriteInt32(0);
                        break;
                    case "local.load": code.WriteByte(0xfe); code.WriteByte(0x0c); code.WriteUInt16(checked((ushort)op.Value)); break;
                    case "local.store": code.WriteByte(0xfe); code.WriteByte(0x0e); code.WriteUInt16(checked((ushort)op.Value)); break;
                    case "argument.store": code.WriteByte(0xfe); code.WriteByte(0x0b); code.WriteUInt16(checked((ushort)op.Value)); break;
                    case "argument.address": code.WriteByte(0xfe); code.WriteByte(0x0a); code.WriteUInt16(checked((ushort)op.Value)); break;
                    case "local.address": code.WriteByte(0xfe); code.WriteByte(0x0d); code.WriteUInt16(checked((ushort)op.Value)); break;
                    case "argument": code.WriteByte(0xfe); code.WriteByte(9); code.WriteUInt16(checked((ushort)op.Value)); break;
                    case "boolean": code.WriteByte(op.Value == 0 ? (byte)0x16 : (byte)0x17); break;
                    case "constant": code.WriteByte(0x20); code.WriteInt32(op.Value); break;
                    case "function.bind":
                        if (op.Target is null) throw new InvalidDataException("callable binding requires a target");
                        if (op.Target.IsStatic) code.WriteByte(0x14); // null receiver for static binding
                        bool virtualBinding = op.Target.IsAbstract || op.Target.IsVirtual;
                        if (virtualBinding) code.WriteByte(0x25); // retain receiver consumed by ldvirtftn
                        code.WriteByte(0xfe); code.WriteByte(virtualBinding ? (byte)7 : (byte)6);
                        code.WriteInt32(op.ConstructedTarget is { } boundOwner ? ConstructedTarget(boundOwner)
                            : op.GenericTarget is { } boundMethod ? GenericTarget(boundMethod) : Target(op.Target));
                        code.WriteByte(0x73); code.WriteInt32(CallableMember(op.Type!, true));
                        break;
                    case "function.invoke": code.WriteByte(0x6f); code.WriteInt32(CallableMember(op.Type!, false)); break;
                    case "new.constructed":
                    case "call.constructed":
                    case "call.virtual.constructed":
                        code.WriteByte(op.Op == "new.constructed" ? (byte)0x73 : op.Op == "call.virtual.constructed" ? (byte)0x6f : (byte)0x28);
                        code.WriteInt32(ConstructedTarget(op.ConstructedTarget!)); break;
                    case "new.object": code.WriteByte(0x73); code.WriteInt32(Target(op.Target!)); break;
                    case "field.import.load":
                    case "field.import.store":
                        bool importedLoad = op.Op == "field.import.load";
                        code.WriteByte(op.ImportedField!.IsStatic ? (importedLoad ? (byte)0x7e : (byte)0x80) : (importedLoad ? (byte)0x7b : (byte)0x7d));
                        code.WriteInt32(ImportedFieldToken(op.ImportedField, op.ImportedConstructedField));
                        break;
                    case "field.load":
                    case "field.address":
                    case "field.store":
                        bool staticField = (op.Field ?? op.ConstructedField!.Definition).IsStatic;
                        if (staticField && op.Op == "field.address") throw new InvalidDataException("static field addresses remain unsupported");
                        code.WriteByte(staticField ? (op.Op == "field.load" ? (byte)0x7e : (byte)0x80) : op.Op == "field.load" ? (byte)0x7b : op.Op == "field.address" ? (byte)0x7c : (byte)0x7d);
                        code.WriteInt32(FieldToken(op.Field, op.ConstructedField)); break;
                    case "object.box":
                    case "object.unbox":
                        bool deferredType = op.Type!.MethodParameterIndex is not null || op.Type.TypeParameterIndex is not null || op.Type.FunctionReturnOperand is not null;
                        if (!deferredType && op.Type.ClassType is not { IsValueType: true } && op.Type.GenericInstance?.Definition.IsValueType != true &&
                            op.Type.ImportedType is not { IsValueType: true } &&
                            op.Type.Primitive is not (PrimitiveType.Boolean or PrimitiveType.SByte or PrimitiveType.Byte or PrimitiveType.Int16 or PrimitiveType.UInt16 or PrimitiveType.Int32 or PrimitiveType.UInt32 or PrimitiveType.Int64 or PrimitiveType.UInt64 or PrimitiveType.IntPtr or PrimitiveType.UIntPtr or PrimitiveType.Single or PrimitiveType.Double))
                            throw new InvalidDataException($"extended boxing operand requires value storage, a generic parameter or a function result projection: {method.DeclaringType?.Name}.{method.Name}: {op.Op} {op.Type}");
                        RequireObjectScope();
                        code.WriteByte(op.Op == "object.box" ? (byte)0x8c : (byte)0xa5);
                        code.WriteInt32(InitializationToken(op.Type!)); break;
                    case "reference.cast":
                    case "reference.test":
                        if (op.Op == "reference.test" && op.Type?.Primitive is
                            PrimitiveType.Boolean or PrimitiveType.SByte or PrimitiveType.Byte or PrimitiveType.Int16 or
                            PrimitiveType.UInt16 or PrimitiveType.Int32 or PrimitiveType.UInt32 or PrimitiveType.Int64 or
                            PrimitiveType.UInt64 or PrimitiveType.IntPtr or PrimitiveType.UIntPtr or PrimitiveType.Single or PrimitiveType.Double)
                        {
                            RequireObjectScope();
                            code.WriteByte(0x75); code.WriteInt32(InitializationToken(op.Type)); break;
                        }
                        if (op.Op == "reference.test" && (op.Type?.TypeParameterIndex is not null || op.Type?.MethodParameterIndex is not null))
                        {
                            RequireObjectScope();
                            code.WriteByte(0x75); code.WriteInt32(TypeToken(op.Type)); break;
                        }
                        if (op.Op == "reference.test" && op.Type?.ImportedType is { IsValueType: true } importedTest)
                        {
                            RequireObjectScope();
                            code.WriteByte(0x75);
                            code.WriteInt32(importedTest.GenericArity == 0
                                ? MetadataTokens.GetToken(ImportedType(importedTest)) : TypeToken(op.Type)); break;
                        }
                        if (op.Op == "reference.test" && op.Type?.GenericInstance is { Definition.IsValueType: true } testedInstance && types.Contains(testedInstance.Definition))
                        {
                            RequireObjectScope();
                            code.WriteByte(0x75); code.WriteInt32(TypeToken(op.Type)); break;
                        }
                        if (op.Op == "reference.test" && op.Type?.ClassType is { IsValueType: true } testedValue && types.Contains(testedValue))
                        {
                            RequireObjectScope();
                            code.WriteByte(0x75); code.WriteInt32(0x02000002 + types.IndexOf(testedValue)); break;
                        }
                        if (op.Type?.ImportedType is { IsValueType: false } importedReference)
                        {
                            code.WriteByte(op.Op == "reference.test" ? (byte)0x75 : (byte)0x74);
                            code.WriteInt32(importedReference.GenericArity == 0
                                ? MetadataTokens.GetToken(ImportedType(importedReference)) : TypeToken(op.Type)); break;
                        }
                        if (op.Type?.Primitive == PrimitiveType.String)
                        {
                            code.WriteByte(op.Op == "reference.test" ? (byte)0x75 : (byte)0x74);
                            code.WriteInt32(MetadataTokens.GetToken(CoreNominalType("String", CoreLibrary))); break;
                        }
                        if (op.Type?.ImportedType is { Namespace: "System", Name: "Object", GenericArity: 0, IsValueType: false, DeclaringType: null } objectTarget && (objectTarget.AssemblyIdentity.Equals(CoreLibrary) || Equals(objectTarget, ExternalObjectRoot)))
                        {
                            code.WriteByte(op.Op == "reference.test" ? (byte)0x75 : (byte)0x74); code.WriteInt32(MetadataTokens.GetToken(CoreType("Object", objectTarget.AssemblyIdentity))); break;
                        }
                        if (op.Type?.ArrayElement is not null || op.Type?.Composition is not null || op.Type?.FunctionSignature is not null)
                        {
                            code.WriteByte(op.Op == "reference.test" ? (byte)0x75 : (byte)0x74);
                            code.WriteInt32(TypeToken(op.Type)); break;
                        }
                        if (op.Type?.GenericInstance is { Definition.IsValueType: false } castInstance && types.Contains(castInstance.Definition))
                        {
                            code.WriteByte(op.Op == "reference.test" ? (byte)0x75 : (byte)0x74); code.WriteInt32(TypeToken(op.Type)); break;
                        }
                        if (op.Type?.ClassType is not { IsValueType: false } castType || !types.Contains(castType))
                            throw new InvalidDataException($"extended {op.Op} requires a local class/interface or core Object: {op.Type?.ClassType?.Name ?? op.Type?.ImportedType?.ToString() ?? op.Type?.Primitive?.ToString() ?? op.Type?.ToString() ?? "unknown"}");
                        code.WriteByte(op.Op == "reference.test" ? (byte)0x75 : (byte)0x74); code.WriteInt32(0x02000002 + types.IndexOf(castType)); break;
                    case "call.constrained":
                        code.WriteByte(0xfe); code.WriteByte(0x16); code.WriteInt32(RuntimeTypeToken(op.Type!));
                        code.WriteByte(op.Target!.IsStatic ? (byte)0x28 : (byte)0x6f);
                        code.WriteInt32(op.ConstructedTarget is { } constrainedTarget ? ConstructedTarget(constrainedTarget) : Target(op.Target));
                        break;
                    case "call.virtual": code.WriteByte(0x6f); code.WriteInt32(Target(op.Target!)); break;
                    case "call.generic":
                    case "call.virtual.generic":
                        code.WriteByte(op.Op == "call.generic" ? (byte)0x28 : (byte)0x6f);
                        code.WriteInt32(GenericTarget(op.GenericTarget!)); break;
                    case "call": code.WriteByte(0x28); code.WriteInt32(Target(op.Target!)); break;
                    case "array.length": code.WriteByte(0x8e); break;
                    case "array.new":
                    case "array.load":
                    case "array.store":
                    case "array.address":
                        code.WriteByte(op.Op == "array.new" ? (byte)0x8d : op.Op == "array.load" ? (byte)0xa3 : op.Op == "array.address" ? (byte)0x8f : (byte)0xa4);
                        code.WriteInt32(InitializationToken(op.Type!)); break;
                    case "local.initialize":
                        code.WriteByte(0xfe); code.WriteByte(0x15); code.WriteInt32(InitializationToken(op.Type!)); break;
                    case "value.pack": case "value.is": case "value.unpack":
                        features |= 2048;
                        code.WriteByte(op.Op == "value.pack" ? (byte)0xf0 : op.Op == "value.is" ? (byte)0xf1 : (byte)0xf2);
                        code.WriteInt32(InitializationToken(op.Type!)); break;
                    case "type.token": code.WriteByte(0xd0); code.WriteInt32(RuntimeTypeToken(op.Type!)); break;
                    case "add.checked": code.WriteByte(0xd6); break;
                    case "add.checked.unsigned": code.WriteByte(0xd7); break;
                    case "multiply.checked": code.WriteByte(0xd8); break;
                    case "multiply.checked.unsigned": code.WriteByte(0xd9); break;
                    case "subtract.checked": code.WriteByte(0xda); break;
                    case "subtract.checked.unsigned": code.WriteByte(0xdb); break;
                    case "add": code.WriteByte(0x58); break;
                    case "subtract": code.WriteByte(0x59); break;
                    case "multiply": code.WriteByte(0x5a); break;
                    case "negate": code.WriteByte(0x65); break;
                    case "and": code.WriteByte(0x5f); break;
                    case "or": code.WriteByte(0x60); break;
                    case "xor": code.WriteByte(0x61); break;
                    case "complement": code.WriteByte(0x66); break;
                    case "shift.left": code.WriteByte(0x62); break;
                    case "shift.right": code.WriteByte(0x63); break;
                    case "divide.unsigned": code.WriteByte(0x5c); break;
                    case "remainder.unsigned": code.WriteByte(0x5e); break;
                    case "shift.right.unsigned": code.WriteByte(0x64); break;
                    case "divide": code.WriteByte(0x5b); break;
                    case "remainder": code.WriteByte(0x5d); break;
                    case "reference.isnull": code.WriteByte(0x14); code.WriteByte(0xfe); code.WriteByte(1); break;
                    case "equal": code.WriteByte(0xfe); code.WriteByte(0x01); break;
                    case "less.unordered": code.WriteByte(0xfe); code.WriteByte(0x05); break;
                    case "greater.unordered": code.WriteByte(0xfe); code.WriteByte(0x03); break;
                    case "less": code.WriteByte(0xfe); code.WriteByte(0x04); break;
                    case "greater": code.WriteByte(0xfe); code.WriteByte(0x02); break;
                    case "duplicate": code.WriteByte(0x25); break;
                    case "pop": code.WriteByte(0x26); break;
                    case "fail":
                        code.WriteByte(0x72); code.WriteInt32(MetadataTokens.GetToken(md.GetOrAddUserString(op.Text!)));
                        code.WriteByte(0x7a); break;
                    case "return": code.WriteByte(0x2a); break;
                    default: throw new InvalidDataException("extended CLI instruction outside profile: " + op.Op);
                }
            }
            if (branches.Count != 0)
            {
                var bytes = code.ToArray();
                foreach (var (operand, label, branchBase) in branches)
                {
                    if (!labels.TryGetValue(label, out var target) || target >= bytes.Length)
                        throw new InvalidDataException("extended CLI branch target outside body");
                    System.Buffers.Binary.BinaryPrimitives.WriteInt32LittleEndian(bytes.AsSpan(operand, 4), target - branchBase);
                }
                code = new BlobBuilder();
                code.WriteBytes(bytes);
            }
            bodyBytes = checked(bodyBytes + code.Count);
            if (code.Count > 65536 || bodyBytes > 1024 * 1024) throw new InvalidDataException("extended CLI body budget exceeded");
            StandaloneSignatureHandle locals = default;
            if (persistedLocals.Count != 0)
            {
                var blob = new BlobBuilder(); blob.WriteByte(7); blob.WriteCompressedInteger(persistedLocals.Count);
                foreach (var local in persistedLocals) Type(blob, local, false, allowByReference: true);
                locals = md.AddStandaloneSignature(md.GetOrAddBlob(blob));
            }
            var rva = method.WriteCliBody(encoder, code, checked(Math.Max(method.MaxStack, method.IsConstructor && !method.DeclaringType!.IsValueType ? 1 : 0) + (method.Instructions.Any(i => i.Op == "function.bind") ? 2 : 0)), locals, MethodBodyAttributes.None, label => labels[label.Index]);
            DeclareMethod(method, signature, rva);
        }
        foreach (var type in types.Where(t => !t.IsInterface))
        {
            foreach (var contract in type.RequiredInterfaceMethods)
            {
                var implementation = type.FindInterfaceImplementation(contract.Name, contract.Signature, contract.IsStatic, contract.Owner)!;
                if (implementation.Definition.ExplicitInterfaceImplementations.Count == 0) continue;
                var owner = contract.Owner.ClassType ?? contract.Owner.GenericInstance?.Definition;
                if (!methods.Contains(contract.Declaration))
                {
                    var externalDeclaration = md.AddMemberReference(MetadataTokens.EntityHandle(RuntimeTypeToken(contract.Owner)),
                        md.GetOrAddString(contract.Name), Signature(contract.Declaration));
                    md.AddMethodImplementation(MetadataTokens.TypeDefinitionHandle(types.IndexOf(type) + 2),
                        MetadataTokens.MethodDefinitionHandle(methods.IndexOf(implementation) + 1), externalDeclaration);
                    continue;
                }
                if (owner is not { IsInterface: true })
                    throw new InvalidDataException("MethodImpl requires an interface declaration");
                var declaration = contract.Owner.GenericInstance is { } construction
                    ? MetadataTokens.EntityHandle(ConstructedTarget(contract.Declaration.MakeConstructedReference(construction.TypeArguments.ToArray())))
                    : (EntityHandle)MetadataTokens.MethodDefinitionHandle(methods.IndexOf(contract.Declaration) + 1);
                md.AddMethodImplementation(MetadataTokens.TypeDefinitionHandle(types.IndexOf(type) + 2),
                    MetadataTokens.MethodDefinitionHandle(methods.IndexOf(implementation) + 1), declaration);
            }
        }
        foreach (var type in types)
        {
            bool first = true;
            foreach (var property in type.Properties)
            {
                var signature = new BlobBuilder();
                signature.WriteByte(property.IsStatic ? (byte)0x08 : (byte)0x28);
                signature.WriteCompressedInteger(property.ParameterTypes.Count);
                Type(signature, property.PropertyType, false, allowSelf: type.IsInterface);
                foreach (var parameter in property.ParameterTypes) Type(signature, parameter, false, allowSelf: type.IsInterface);
                var handle = md.AddProperty(PropertyAttributes.None, md.GetOrAddString(property.Name), md.GetOrAddBlob(signature));
                foreach (var attribute in property.Definition.CustomAttributes)
                    WriteAttribute(attribute, MetadataTokens.GetToken(handle));
                if (first)
                {
                    md.AddPropertyMap(MetadataTokens.TypeDefinitionHandle(types.IndexOf(type) + 2), handle);
                    first = false;
                }
                if (property.GetMethod is { } getter) md.AddMethodSemantics(handle, MethodSemanticsAttributes.Getter, MetadataTokens.MethodDefinitionHandle(Array.IndexOf(methods, getter) + 1));
                if (property.SetMethod is { } setter) md.AddMethodSemantics(handle, MethodSemanticsAttributes.Setter, MetadataTokens.MethodDefinitionHandle(Array.IndexOf(methods, setter) + 1));
            }
        }
        var entry = EntryPoint is null ? default : MetadataTokens.MethodDefinitionHandle(Array.IndexOf(methods, EntryPoint) + 1);
        var builder = new ManagedPEBuilder(new PEHeaderBuilder(imageCharacteristics: Characteristics.ExecutableImage | Characteristics.LargeAddressAware),
            new MetadataRootBuilder(md), bodies, entryPoint: entry, strongNameSignatureSize: 0, flags: CorFlags.ILOnly);
        var output = new BlobBuilder(); builder.Serialize(output);
        var image = output.ToArray();
        var namespaceOffsets = new Dictionary<string, int>();
        using (var pe = new PEReader(new MemoryStream(image)))
        {
            var reader = pe.GetMetadataReader();
            var heap = image.AsSpan(pe.PEHeaders.MetadataStartOffset + reader.GetHeapMetadataOffset(HeapIndex.String), reader.GetHeapSize(HeapIndex.String));
            foreach (var ns in namespaces.Select(r => r.Namespace).Concat(declarationModules ?? []).Distinct())
            {
                if (ns.Length == 0) { namespaceOffsets.Add(ns, 0); continue; }
                var bytes = System.Text.Encoding.UTF8.GetBytes(ns + "\0");
                int found = heap.IndexOf(bytes);
                if (found < 0) throw new InvalidDataException("namespace missing from strings heap");
                namespaceOffsets.Add(ns, found);
            }
            int offset = pe.PEHeaders.MetadataStartOffset + reader.GetTableMetadataOffset(TableIndex.MemberRef);
            int size = reader.GetTableRowSize(TableIndex.MemberRef);
            foreach (var (row, parent) in parents) BinaryPrimitives.WriteUInt16LittleEndian(image.AsSpan(offset + row * size), parent);
        }
        var primitiveBindings = types.Where(t => t.NativePrimitive is not null || t.NativeGrapheme).ToArray();
        if (primitiveBindings.Length != 0) features |= 256;
        var memoryViews = types.Where(t => t.Definition.MemoryView is not null).ToArray();
        if (memoryViews.Length != 0) features |= 512;
        var closedHierarchies = types.Where(t => t.Definition.IsClosedHierarchy).ToArray();
        if (closedHierarchies.Length != 0) features |= 1024;
        if (functionConstraints.Count != 0) features |= 4096;
        if (arrayBacking is not null)
        {
            ValidateArrayBacking(arrayBacking);
            features |= 16384;
        }
        var extension = new BlobBuilder(); extension.WriteBytes("NXMD"u8.ToArray());
        extension.WriteUInt16(1); extension.WriteUInt16(0); extension.WriteUInt32(features);
        extension.WriteInt32(namespaces.Count);
        foreach (var row in namespaces) { extension.WriteInt32(row.Token); extension.WriteInt32(namespaceOffsets[row.Namespace]); }
        if (declarationModules is not null)
        {
            extension.WriteInt32(declarationModules.Length);
            foreach (var name in declarationModules) extension.WriteInt32(namespaceOffsets[name]);
        }
        if (primitiveBindings.Length != 0)
        {
            extension.WriteInt32(primitiveBindings.Length);
            foreach (var type in primitiveBindings)
            {
                extension.WriteInt32(0x02000002 + types.IndexOf(type));
                extension.WriteByte(type.NativeGrapheme ? (byte)0x80 : AssemblyDefinition.PrimitiveStorageKinds.Single(p => p.Value == type.NativePrimitive).Key);
                extension.WriteByte(type.Definition.IsNativePrimitiveReference ? (byte)1 : (byte)0);
                extension.WriteUInt16(0);
            }
        }
        if (memoryViews.Length != 0)
        {
            extension.WriteInt32(memoryViews.Length);
            foreach (var type in memoryViews)
            {
                extension.WriteInt32(0x02000002 + types.IndexOf(type));
                extension.WriteByte((byte)type.Definition.MemoryView!.Value);
                extension.WriteByte(0); extension.WriteUInt16(0);
            }
        }
        if (closedHierarchies.Length != 0)
        {
            extension.WriteInt32(closedHierarchies.Length);
            foreach (var type in closedHierarchies) extension.WriteInt32(0x02000002 + types.IndexOf(type));
        }
        if (functionConstraints.Count != 0)
        {
            extension.WriteInt32(functionConstraints.Count);
            foreach (var token in functionConstraints) extension.WriteInt32(token);
        }
        if (arrayBacking is not null)
            extension.WriteInt32(0x02000002 + types.IndexOf(arrayBacking));
        if (dependentSignatures.Count != 0)
        {
            extension.WriteInt32(dependentSignatures.Count);
            foreach (var dependentEntry in dependentSignatures)
            {
                extension.WriteInt32(dependentEntry.Method); extension.WriteInt32(dependentEntry.Type); extension.WriteInt32(dependentEntry.Boxed);
            }
        }
        var result = ExtendedCliContainer.Attach(image, extension.ToArray());
        _ = AssemblyDefinition.ReadExtendedCliAssembly(result);
        return result;
    }
}
