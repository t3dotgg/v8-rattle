// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

//! All descriptors: how machine code is called. V8 has this list in `src/codegen/interface-descriptors.h`.
//! `descriptor_table.rs` has what they are, but for those that are structs in `interface_descriptors.rs`.
pub(crate) use crate::torque_builtins::torque_descriptor_list;

/// Hands all descriptors to a macro: these, and Torque's, which are `Name(results, has a context, types of the results and parameters)`.
macro_rules! descriptor_list {
    ($to:ident) => { tsan_descriptor_list! { [$to]
        Abort
        AddStringConstantInternalizeWithVector
        AddStringConstantInternalizeTrampoline
        Allocate
        CallApiCallbackGeneric
        CallApiCallbackOptimized
        CallApiGetter
        CallApiSetter
        ArrayConstructor
        ArrayNArgumentsConstructor
        ArrayNoArgumentConstructor
        ArraySingleArgumentConstructor
        AsyncFunctionStackParameter
        BaselineLeaveFrame
        BaselineOutOfLinePrologue
        BigIntToI32Pair
        BigIntToI64
        BinaryOp
        BinaryOp_Baseline
        BinaryOp_WithFeedback
        BinaryOp_WithEmbeddedFeedback
        BinaryOp_WithEmbeddedFeedbackOffset
        CallForwardVarargs
        CallFunctionTemplate
        CallFunctionTemplateGeneric
        CallTrampoline
        CallTrampoline_Baseline
        CallTrampoline_Baseline_Compact
        CallTrampoline_WithFeedback
        CallVarargs
        CallWithArrayLike
        CallWithArrayLike_WithFeedback
        CallWithSpread
        CallWithSpread_Baseline
        CallWithSpread_WithFeedback
        CEntryDummy
        CEntryForCPPBuiltin
        CloneObjectBaseline
        CloneObjectWithVector
        Compare
        CompareNoContext
        StringEqual
        Compare_Baseline
        CompareAndTryPatchCode
        BinaryOpAndTryPatchCode
        UnaryOpAndTryPatchCode
        Compare_WithFeedback
        Compare_WithEmbeddedFeedback
        Compare_WithEmbeddedFeedbackOffset
        Construct_Baseline
        ConstructForwardVarargs
        ConstructForwardAllArgs
        ConstructForwardAllArgs_Baseline
        ConstructForwardAllArgs_WithFeedback
        ConstructStub
        ConstructVarargs
        ConstructWithArrayLike
        Construct_WithFeedback
        ConstructWithSpread
        ConstructWithSpread_Baseline
        ConstructWithSpread_WithFeedback
        ContextOnly
        CopyDataPropertiesWithExcludedProperties
        CopyDataPropertiesWithExcludedPropertiesOnStack
        CppBuiltinAdaptor
        CreateFromSlowBoilerplateHelper
        DefineKeyedOwn
        DefineKeyedOwnBaseline
        DefineKeyedOwnWithVector
        FastNewObject
        FindNonDefaultConstructorOrConstruct
        ForInPrepare
        ForOfNextResultDeoptContinuation
        ForOfNextLoadDoneLazyDeoptContinuation
        ForOfNextLoadValueEagerDeoptContinuation
        ForOfNextLoadValueLazyDeoptContinuation
        GetIteratorStackParameter
        GetProperty
        GrowArrayElements
        I32PairToBigInt
        I64ToBigInt
        InterpreterCEntry1
        InterpreterCEntry2
        InterpreterDispatch
        InterpreterPushArgsThenCall
        InterpreterPushArgsThenConstruct
        JSEntry
        JSTrampoline
        KeyedHasICBaseline
        KeyedHasICWithVector
        KeyedLoad
        KeyedLoadBaseline
        EnumeratedKeyedLoadBaseline
        KeyedLoadWithVector
        EnumeratedKeyedLoad
        Load
        LoadBaseline
        LoadGlobal
        LoadGlobalBaseline
        LoadGlobalNoFeedback
        LoadGlobalWithVector
        LoadNoFeedback
        LoadWithReceiverAndVector
        LoadWithReceiverBaseline
        LoadWithVector
        LoadWithVectorAndHandler
        LookupWithVector
        LookupTrampoline
        LookupBaseline
        MaglevOptimizeCodeOrTailCallOptimizedCodeSlot
        NewHeapNumber
        NoContext
        OnStackReplacement
        ProxyGetPropertyTrapResultLazyDeoptContinuation
        ProxySetPropertyTrapResultLazyDeoptContinuation
        RegExpTrampoline
        RestartFrameTrampoline
        ResumeGenerator
        ResumeGeneratorBaseline
        RunMicrotasks
        RunMicrotasksEntry
        SingleParameterOnStack
        Store
        StoreNoFeedback
        StoreBaseline
        StoreGlobal
        StoreGlobalBaseline
        StoreGlobalWithVector
        StoreTransition
        StoreWithVector
        StoreWithVectorAndHandler
        StringAtAsString
        StringSubstring
        SuspendGeneratorBaseline
        TypeConversion
        TypeConversion_Baseline
        TypeConversionNoContext
        Typeof
        UnaryOp_Baseline
        UnaryOp_WithEmbeddedFeedback
        UnaryOp_WithEmbeddedFeedbackOffset
        Void
        WasmAllocateShared
        WasmFXResume
        WasmFXResumeThrow
        WasmFXResumeThrowRef
        WasmFXSuspend
        WasmFXSwitch
        WasmFXReturn
        WasmDummy
        WasmFloat32ToNumber
        WasmFloat64ToTagged
        WasmJSToWasmWrapper
        WasmToJSWrapper
        WasmSuspend
        WasmHandleStackOverflow
        WriteBarrier
        TrustedPointerWriteBarrier
    } };
    (@after_tsan $($before:tt)*) => { torque_descriptor_list! { $($before)*
        // The TFS builtins have one each.
        FastNewClosure
        OrderedHashTableHealIndex
        CopyFastSmiOrObjectElements
        LoadIC_NativeDataProperty
        EnqueueMicrotask
        HasProperty
        DeleteProperty
        CopyDataProperties
        SetDataProperties
        ProxyGetPropertyFastPath
        ArrayIncludesSmi
        ArrayIncludesSmiOrObject
        ArrayIncludesPackedDoubles
        ArrayIncludesHoleyDoubles
        ArrayIndexOfSmi
        ArrayIndexOfSmiOrObject
        ArrayIndexOfPackedDoubles
        ArrayIndexOfHoleyDoubles
        CloneFastJSArray
        CloneFastJSArrayFillingHoles
        ExtractFastJSArray
        CreateArrayFromSlowBoilerplate
        CreateObjectFromSlowBoilerplate
        AsyncFunctionEnter
        AsyncFunctionReject
        AsyncFunctionResolve
        AsyncFunctionAwait
        CreateIterResultObject
        CreateGeneratorObject
        IterableToList
        IterableToFixedArray
        IterableToListWithSymbolLookup
        IterableToFixedArrayWithSymbolLookupSlow
        IterableToListMayPreserveHoles
        IterableToListConvertHoles
        IterableToFixedArrayForWasm
        StringListFromIterable
        FindOrderedHashMapEntry
        MapIteratorToList
        ObjectToString
        ForInEnumerate
        ForInFilter
        RegExpExecAtom
        RegExpConstructResult
        RegExpAddNamedCaptures
        FindOrderedHashSetEntry
        SetOrSetIteratorToList
        ShadowRealmGetWrappedValue
        WasmGetOwnProperty
        WeakMapLookupHashIndex
        WeakCollectionDelete
        WeakCollectionSet
        AsyncGeneratorResolve
        AsyncGeneratorReject
        AsyncGeneratorYieldWithAwait
        AsyncGeneratorReturn
        AsyncGeneratorResumeNext
        AsyncGeneratorAwait
        StringAdd_NoMapCheck
        WasmStringAdd_NoMapCheck
        SubString
        GetPropertyWithReceiver
        SetProperty
        CreateDataProperty
        GetOwnPropertyDescriptor
        OrdinaryGetOwnPropertyDescriptor
        CheckMaglevType
        StringToLowerCaseIntl
        WasmStringToLowerCaseIntl
    } };
}

pub(crate) use descriptor_list;

/// Only a build for ThreadSanitizer has builtins for loads and stores.
#[cfg(feature = "tsan")]
macro_rules! tsan_descriptor_list {
    ($($before:tt)*) => { descriptor_list! { @after_tsan $($before)* TSANLoad TSANStore } };
}
#[cfg(not(feature = "tsan"))]
macro_rules! tsan_descriptor_list {
    ($($before:tt)*) => { descriptor_list! { @after_tsan $($before)* } };
}
pub(crate) use tsan_descriptor_list;

macro_rules! numbers {
    ($($name:ident $(($($data:tt)*))?)*) => {
        /// Only here to count.
        #[allow(non_camel_case_types)]
        #[repr(u32)]
        enum Number { $($name,)* Count }

        /// The number of each descriptor, `CallDescriptors::Key` in C++.
        #[allow(non_upper_case_globals)]
        pub mod descriptor {
            use super::Number;
            $(pub const $name: u32 = Number::$name as u32;)*
            pub const NUMBER_OF_DESCRIPTORS: u32 = Number::Count as u32;

            // Builtins that are entered in a way of their own.
            pub const DeoptimizationEntry: u32 = Void;
            pub const ContinueToBuiltin: u32 = Void;
        }
    };
}
descriptor_list!(numbers);
