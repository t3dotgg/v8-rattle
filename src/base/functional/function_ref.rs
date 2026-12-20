// Copyright 2022 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Originally in Chromium as "base/functional/function_ref.h"
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/functional/function-ref.h

use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::{
    absl_FunctionRef_fn_3f958, absl_FunctionRef_fn_4df43, absl_FunctionRef_fn_97513, absl_FunctionRef_fn_b6fa5,
    absl_FunctionRef_fn_b749b, absl_FunctionRef_fn_c4602, absl_FunctionRef_fn_c8a8f, absl_FunctionRef_fn_eae47,
    absl_FunctionRef_fn_ef926,
};
use crate::src::api::api::Isolate_RetryCustomAllocate_Lambda;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::compiler::heap_refs::JSFunctionRef;
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675,
    WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695,
};
use crate::src::heap::cppgc_internal::object_allocator::{
    ObjectAllocator_OutOfLineAllocateImpl_Lambda_184, ObjectAllocator_OutOfLineAllocateImpl_Lambda_221,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_NewJSDispatchHandle_Lambda;
use crate::src::heap::heap::{Heap_AllocateExternalBackingStore_Lambda, Heap_CollectGarbageWithRetry_Lambda};
use crate::src::heap::heap_allocator::HeapAllocator_AllocateRawSlowPath_Lambda;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::maglev::maglev_graph_builder::{
    MaglevGraphBuilder, MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11115,
    MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11137,
    MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11233,
    MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11238,
    MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11242,
    MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5284,
    MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5333,
    MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5337,
    MaglevGraphBuilder_BuildGetKeyedProperty_Lambda, MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14129,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14134,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14135, MaglevGraphBuilder_Lambda_1172,
    MaglevGraphBuilder_Lambda_1182, MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4926,
    MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4938,
    MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4942,
    MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5167,
    MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5189,
    MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5194,
    MaglevGraphBuilder_TryBuildLoadNamedProperty_Lambda,
    MaglevGraphBuilder_TryBuildNamedAccess_FunctionRef_fn_ref_Lambda, MaglevGraphBuilder_TryBuildNamedAccess_Lambda,
    MaglevGraphBuilder_TryBuildNewConsString_Lambda_1950, MaglevGraphBuilder_TryBuildNewConsString_Lambda_1955,
    MaglevGraphBuilder_TryBuildNewConsString_Lambda_1956,
    MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1958,
    MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6385,
    MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6389,
    MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6390, MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7844,
    MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7855, MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908,
    MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922, MaglevGraphBuilder_TryReduceArrayMap_Lambda_7929,
    MaglevGraphBuilder_TryReduceArrayMap_Lambda_7943,
    MaglevGraphBuilder_TryReduceCollectionIteratorPrototypeNext_Lambda,
    MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12952,
    MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12957,
    MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12964,
    MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11479,
    MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11487,
    MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11496,
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_15920, MaglevGraphBuilder_TryReduceGetIterator_Lambda_15926,
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_15929, MaglevGraphBuilder_TryReduceGetIterator_Lambda_15960,
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15953,
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15956,
    MaglevGraphBuilder_TryReduceReflectGet_Lambda_10595, MaglevGraphBuilder_TryReduceReflectGet_Lambda_10598,
    MaglevGraphBuilder_TryReduceReflectGet_Lambda_10611, MaglevGraphBuilder_TryReduceReflectHas_Lambda_10628,
    MaglevGraphBuilder_TryReduceReflectHas_Lambda_10631, MaglevGraphBuilder_TryReduceReflectHas_Lambda_10635,
    MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3169, MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3172,
    MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3176, MaglevGraphBuilder_VisitDefineKeyedOwnProperty_Lambda,
    MaglevGraphBuilder_VisitDefineNamedOwnPropertyHelper_Lambda,
    MaglevGraphBuilder_VisitGetNamedPropertyFromSuper_Lambda, MaglevGraphBuilder_VisitGetPrivateField_Lambda,
    MaglevGraphBuilder_VisitSetKeyedProperty_Lambda, MaglevGraphBuilder_VisitSetNamedProperty_Lambda,
    MaglevGraphBuilder_VisitSetPrivateField_Lambda, Subgraph_MaglevGraphBuilder,
    maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_45e06,
    maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_b30ee,
    maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_f07b9,
    maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_23bda,
    maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_59f3d,
    maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_2d407,
    maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_d8846,
    maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_edef0,
};
use crate::src::maglev::maglev_graph_optimizer::{
    MaglevGraphOptimizer, MaglevGraphOptimizer_VisitCall_Lambda_1724, Subgraph_MaglevGraphOptimizer,
};
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda;
use crate::src::maglev::maglev_reducer::{
    BranchResult, MaglevReducer_BuildFloat64Sign_Lambda_4546, MaglevReducer_BuildFloat64Sign_Lambda_4547,
    MaglevReducer_BuildFloat64Sign_Lambda_call_Lambda_4553, MaglevReducer_BuildFloat64Sign_Lambda_call_Lambda_4556,
    MaglevReducer_BuildInt32Sign_Lambda_4527, MaglevReducer_BuildInt32Sign_Lambda_4528,
    MaglevReducer_BuildInt32Sign_Lambda_call_Lambda_4534, MaglevReducer_BuildInt32Sign_Lambda_call_Lambda_4535,
    MaglevReducer_EagerDeoptFrameScope, MaglevReducer_LazyDeoptFrameScope,
    MaglevReducer_MaglevGraphBuilder_BranchBuilder, MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329,
    MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
    MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335,
    MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
    MaglevReducer_TryReduceStringPrototypeCharAt_Lambda_6767, MaglevReducer_TryReduceStringPrototypeCharAt_Lambda_6768,
    MaglevReducer_TryReduceStringPrototypeCharCodeAt_Lambda_6824,
    MaglevReducer_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
    MaglevReducer_TryReduceStringPrototypeCodePointAt_Lambda_6873,
    MaglevReducer_TryReduceStringPrototypeCodePointAt_Lambda_6874,
    MaglevReducer_TryReduceStringPrototypeSlice_Lambda_6907, MaglevReducer_TryReduceStringPrototypeSlice_Lambda_6908,
    ReduceResult, maglev_MaglevReducer_BuildInt32Max_Lambda_4503_18665,
    maglev_MaglevReducer_BuildInt32Max_Lambda_4503_390b3, maglev_MaglevReducer_BuildInt32Min_Lambda_4517_0371d,
    maglev_MaglevReducer_BuildInt32Min_Lambda_4517_ce95b,
    maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_09181,
    maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_43b22,
    maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_77e96,
    maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_fe757,
    maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_36fe0,
    maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_813d3,
    maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_914a4,
    maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_c3ac6,
    maglev_MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_ca113,
    maglev_MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f7d59,
};
use crate::src::objects::backing_store::{
    BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_366,
    BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_386,
};
use crate::src::regexp::x64::regexp_macro_assembler_x64::{
    RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_756, RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_Lambda,
};
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::stacks::{GetBufferSizeAndAlignmentFor_Lambda, StackMemory_IterateWasmFXRoots_Lambda};
use crate::src::wasm::turboshaft_graph_interface::{
    TurboshaftGraphBuildingInterface_ContBind_Lambda, TurboshaftGraphBuildingInterface_ResumeHandler_Lambda,
    TurboshaftGraphBuildingInterface_Resume_Lambda, TurboshaftGraphBuildingInterface_Suspend_Lambda_4531,
    TurboshaftGraphBuildingInterface_Suspend_Lambda_4544, TurboshaftGraphBuildingInterface_Switch_Lambda,
    TurboshaftGraphBuildingInterface_UnpackResumeReturns_Lambda,
};
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};
use crate::src::wasm::wasm_code_manager::WasmCodeManager_NewNativeModule_Lambda;

/// A non-owning reference to any invocable object (e.g. function pointer, method
/// pointer, functor, lambda, et cetera) suitable for use as a type-erased
/// argument to ForEach-style functions or other visitor patterns that:
///
/// - do not need to copy or take ownership of the argument
/// - synchronously call the invocable that was passed as an argument
///
/// `base::FunctionRef` makes no heap allocations: it is trivially copyable and
/// should be passed by value.
///
/// `base::FunctionRef` has no null/empty state: a `base::FunctionRef` is always
/// valid to invoke.
///
/// The usual lifetime precautions for other non-owning references types (e.g.
/// `std::string_view`, `base::span`) also apply to `base::FunctionRef`.
/// `base::FunctionRef` should typically be used as an argument; returning a
/// `base::FunctionRef` or storing a `base::FunctionRef` as a field is dangerous
/// and likely to result in lifetime bugs.
///
/// `base::RepeatingCallback` and `base::BindRepeating()` is another common way
/// to represent type-erased invocable objects. In contrast, it requires a heap
/// allocation and is not trivially copyable. It should be used when there are
/// ownership requirements (e.g. partial application of arguments to a function
/// stored for asynchronous execution).
///
/// Note: `base::FunctionRef` is similar to `absl::FunctionRef<R(Args...)>`, but
/// with stricter conversions between function types. Return type conversions are
/// allowed (e.g. `int` -> `bool`, `Derived*` -> `Base*`); other than that,
/// function parameter types must match exactly, and return values may not be
/// silently discarded, e.g. `absl::FunctionRef` allows the following:
///
///   // Silently discards `42`.
///   [] (absl::FunctionRef<void()> r) {
///     r();
///   }([] { return 42; });
///
/// But with `base::FunctionRef`:
///
///   // Does not compile!
///   [] (base::FunctionRef<void()> r) {
///     r();
///   }([] { return 42; });
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionRef<T> {
    pub wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef<T>,
}

pub type base_FunctionRef_fn_a95f1 = FunctionRef<unsafe fn(usize, *mut ValueNode) -> bool>;

pub type base_FunctionRef_fn_50d3d = FunctionRef<unsafe fn(usize, u32, u32) -> Float32>;

pub type base_FunctionRef_fn_a673f =
    FunctionRef<unsafe fn(usize, *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder) -> BranchResult>;

pub type base_FunctionRef_fn_80711 = FunctionRef<
    unsafe fn(
        *mut MaglevReducer_EagerDeoptFrameScope<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>,
        usize,
        usize,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
    ),
>;

pub type base_FunctionRef_fn_d9bc1 = FunctionRef<
    unsafe fn(
        *mut MaglevReducer_LazyDeoptFrameScope<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>,
        usize,
        usize,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
    ),
>;

pub type base_FunctionRef_fn_4e4b8 = FunctionRef<unsafe fn(usize, *mut ValueNode) -> ReduceResult>;

pub type base_FunctionRef_fn_84929 = FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>;

pub type base_FunctionRef_fn_5e21f = FunctionRef<unsafe fn(usize, usize, i32)>;

pub type base_FunctionRef_fn_a13bc = FunctionRef<unsafe fn(usize, u8, u8)>;

impl FunctionRef<unsafe fn(usize) -> bool> {
    /// `LIFETIME_BOUND` is important; since `FunctionRef` retains
    /// only a reference to `functor`, `functor` must outlive `this`.
    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_88790(functor: *const Isolate_RetryCustomAllocate_Lambda) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> bool,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_0b924(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_48907(
        functor: *const ObjectAllocator_OutOfLineAllocateImpl_Lambda_184,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> bool,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_aeafc(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_3c2b4(
        functor: *const ObjectAllocator_OutOfLineAllocateImpl_Lambda_221,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> bool,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_3de0b(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_6cfc6(
        functor: *const FactoryBase_NewJSDispatchHandle_Lambda<LocalFactory>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> bool,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_2da20(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_5923b(
        functor: *const FactoryBase_NewJSDispatchHandle_Lambda<Factory>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> bool,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_77d39(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_06ce1(
        functor: *const HeapAllocator_AllocateRawSlowPath_Lambda,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> bool,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_34e88(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_596f2(functor: *const Heap_CollectGarbageWithRetry_Lambda) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> bool,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_dbf26(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_b754e(
        functor: *const Heap_AllocateExternalBackingStore_Lambda,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> bool,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_f2d9f(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_c4f0e(
        functor: *const BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_366,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> bool,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_8a118(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_f0e59(
        functor: *const BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_386,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> bool,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_27b6e(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_af4e1(functor: *const WasmCodeManager_NewNativeModule_Lambda) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> bool,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_f1ab7(functor),
        }
    }
}

impl base_FunctionRef_fn_a95f1 {
    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_9a5d5(
        functor: *const MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_b6fa5::absl_new_Lambda_ref_void_Lambda_ref_111_0a8ba(functor) }
    }
}

impl base_FunctionRef_fn_a673f {
    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_a3e89(
        functor: *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10595,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_7d686(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_5d708(
        functor: *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10628,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_72bbc(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_c7318(
        functor: *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11233,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_3d487(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_fe65d(
        functor: *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11496,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_0b54d(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_0a2d5(
        functor: *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12952,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_196dc(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_51b87(
        functor: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14129<0>,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_40485(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_f7754(
        functor: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14129<1>,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_19e0b(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_056bc(
        functor: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14129<2>,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_9d23b(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_ee1ae(
        functor: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15953,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_6a707(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_1ee1e(
        functor: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15960,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_1c9f4(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_162d8(
        functor: *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_2d407,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_1bab3(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_8887c(
        functor: *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_f07b9,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_822b1(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_25705(
        functor: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1950,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_63ccf(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_7b754(
        functor: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1958,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_050f3(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_95813(
        functor: *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3169,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_15f45(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_6d5c5(
        functor: *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4938,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_657f4(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_afdb6(
        functor: *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5189,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_6c6e7(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_e3893(
        functor: *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5333,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_a2be9(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_99868(
        functor: *const MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6385<
            *mut MaglevGraphBuilder_VisitGetNamedPropertyFromSuper_Lambda,
        >,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_a196f(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_e0107(
        functor: *const MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6385<
            *mut MaglevGraphBuilder_TryBuildLoadNamedProperty_Lambda,
        >,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_989d2(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_91e52(
        functor: *const MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6385<
            *mut MaglevGraphBuilder_BuildGetKeyedProperty_Lambda,
        >,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c4602::absl_new_Lambda_ref_void_Lambda_ref_111_078ca(functor) }
    }
}

impl base_FunctionRef_fn_80711 {
    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_9127e(
        functor: *const MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7855,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_b749b::absl_new_Lambda_ref_void_Lambda_ref_111_c2dab(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_b66f7(
        functor: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7943,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_b749b::absl_new_Lambda_ref_void_Lambda_ref_111_d4fa8(functor) }
    }
}

impl base_FunctionRef_fn_d9bc1 {
    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_fd0f8(
        functor: *const MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7844,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_ef926::absl_new_Lambda_ref_void_Lambda_ref_111_e5564(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_fff47(
        functor: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7929,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_ef926::absl_new_Lambda_ref_void_Lambda_ref_111_03c7c(functor) }
    }
}

impl FunctionRef<unsafe fn(usize) -> ReduceResult> {
    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_d84c3(
        functor: *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10598,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_98ba1(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_65388(
        functor: *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10611,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_6e8e0(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_435ce(
        functor: *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10631,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_fe7cc(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_9bcc7(
        functor: *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10635,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_1b9c9(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_8c554(
        functor: *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11238,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_34316(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_f2efd(
        functor: *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11242,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_1986f(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_b5832(
        functor: *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11479,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_1abf5(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_72cec(
        functor: *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11487,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_d0f71(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_a9222(
        functor: *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12957,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_6d012(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_d3fb0(
        functor: *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12964,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_9052d(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_fa684(
        functor: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14134<1>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_588ad(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_57792(
        functor: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14134<2>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_222ca(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_4c6d1(
        functor: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14134<0>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_b378b(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_5cce8(
        functor: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14135<0>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_255f4(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_bf621(
        functor: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14135<2>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_7c1fa(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_4b044(
        functor: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14135<1>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_32039(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_d1a4e(
        functor: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15920,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_86f16(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_bca55(
        functor: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15926,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_54f98(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_b78a6(
        functor: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15929,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_da078(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_3ca7c(
        functor: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15956,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_3286b(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_d41e6(
        functor: *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_edef0,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_c8aa8(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_26f1e(
        functor: *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_d8846,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_ee152(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_c9959(
        functor: *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_45e06,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_b931d(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_4d096(
        functor: *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_b30ee,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_ab4c5(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_620f8(
        functor: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1955,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_2cb0e(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_dbcf9(
        functor: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1956,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_f9f76(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_af37a(
        functor: *const maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_23bda,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_7001e(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_db279(
        functor: *const maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_59f3d,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_00ea9(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_becf3(
        functor: *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3172,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_1dc66(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_42223(
        functor: *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3176,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_b8b6e(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_54020(
        functor: *const MaglevGraphBuilder_TryBuildNamedAccess_FunctionRef_fn_ref_Lambda,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_a730c(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_f3295(
        functor: *const MaglevGraphBuilder_TryBuildNamedAccess_Lambda<
            *mut MaglevGraphBuilder_VisitGetPrivateField_Lambda,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_c6867(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_49415(
        functor: *const MaglevGraphBuilder_TryBuildNamedAccess_Lambda<
            *mut MaglevGraphBuilder_VisitSetNamedProperty_Lambda,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_351a6(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_1ab98(
        functor: *const MaglevGraphBuilder_TryBuildNamedAccess_Lambda<
            *mut MaglevGraphBuilder_TryBuildLoadNamedProperty_Lambda,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_f2862(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_8086f(
        functor: *const MaglevGraphBuilder_TryBuildNamedAccess_Lambda<
            *mut MaglevGraphBuilder_VisitDefineNamedOwnPropertyHelper_Lambda,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_fbbf1(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_7cd8d(
        functor: *const MaglevGraphBuilder_TryBuildNamedAccess_Lambda<
            *mut MaglevGraphBuilder_BuildGetKeyedProperty_Lambda,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_6e225(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_fb064(
        functor: *const MaglevGraphBuilder_TryBuildNamedAccess_Lambda<
            *mut MaglevGraphBuilder_VisitGetNamedPropertyFromSuper_Lambda,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_5943b(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_a2e96(
        functor: *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4926,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_2cc17(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_98982(
        functor: *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4942,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_a8ff9(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_d0cab(
        functor: *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5167,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_edfd9(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_ee3d1(
        functor: *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5194,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_a2df4(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_0db1c(
        functor: *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5284,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_ff04a(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_2dcfa(
        functor: *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5337,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_6b298(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_61868(
        functor: *const MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6389<
            *mut MaglevGraphBuilder_TryBuildLoadNamedProperty_Lambda,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_f473d(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_96d11(
        functor: *const MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6389<
            *mut MaglevGraphBuilder_VisitGetNamedPropertyFromSuper_Lambda,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_13578(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_665fd(
        functor: *const MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6389<
            *mut MaglevGraphBuilder_BuildGetKeyedProperty_Lambda,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_d3f83(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_2d85d(
        functor: *const MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6390<
            *mut MaglevGraphBuilder_VisitGetNamedPropertyFromSuper_Lambda,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_a0227(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_fecb0(
        functor: *const MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6390<
            *mut MaglevGraphBuilder_BuildGetKeyedProperty_Lambda,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_f675b(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_beb3f(
        functor: *const MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6390<
            *mut MaglevGraphBuilder_TryBuildLoadNamedProperty_Lambda,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_84c32(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_762d6(
        functor: *const MaglevGraphBuilder_VisitSetPrivateField_Lambda,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_c5ce7(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_6bf51(
        functor: *const MaglevGraphBuilder_VisitSetKeyedProperty_Lambda,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_3b7da(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_31719(
        functor: *const MaglevGraphBuilder_VisitDefineKeyedOwnProperty_Lambda,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_04155(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_bb1d4(
        functor: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_77e96,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_4962f(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_022d0(
        functor: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_09181,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_4c419(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_182ec(
        functor: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_36fe0,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_9a7b1(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_00234(
        functor: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_813d3,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_58d42(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_b4382(
        functor: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_914a4,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_91ff6(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_a00fe(
        functor: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_c3ac6,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_44bba(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_63cc9(
        functor: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_43b22,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_d3716(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_1ea0c(
        functor: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_fe757,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_f6a2c(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_04370(
        functor: *const maglev_MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_ca113<
            MaglevGraphOptimizer,
            Subgraph_MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_df3ab(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_e702c(
        functor: *const maglev_MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_ca113<
            MaglevGraphBuilder,
            Subgraph_MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_d990d(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_430ba(
        functor: *const maglev_MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f7d59<
            MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_a7d63(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_5c56e(
        functor: *const maglev_MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f7d59<
            MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_38144(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_58c13(
        functor: *const MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329<
            MaglevGraphBuilder,
            Subgraph_MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_79caa(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_29992(
        functor: *const MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329<
            MaglevGraphOptimizer,
            Subgraph_MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_11cd8(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_53bb2(
        functor: *const MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335<
            MaglevGraphOptimizer,
            Subgraph_MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_6cac4(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_b8a03(
        functor: *const MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335<
            MaglevGraphBuilder,
            Subgraph_MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_d5130(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_78fbd(
        functor: *const MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379<
            MaglevGraphOptimizer,
            Subgraph_MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_09e61(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_cdabb(
        functor: *const MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379<
            MaglevGraphBuilder,
            Subgraph_MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_79d9e(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_b4b49(
        functor: *const MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383<
            MaglevGraphOptimizer,
            Subgraph_MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_d29dd(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_15752(
        functor: *const MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383<
            MaglevGraphBuilder,
            Subgraph_MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_8f58b(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_e98a6(
        functor: *const maglev_MaglevReducer_BuildInt32Max_Lambda_4503_390b3<MaglevGraphBuilder>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_d8718(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_aa5b7(
        functor: *const maglev_MaglevReducer_BuildInt32Max_Lambda_4503_390b3<MaglevGraphOptimizer>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_1fa7b(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_9ab06(
        functor: *const maglev_MaglevReducer_BuildInt32Max_Lambda_4503_18665<MaglevGraphBuilder>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_a6ff1(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_79493(
        functor: *const maglev_MaglevReducer_BuildInt32Max_Lambda_4503_18665<MaglevGraphOptimizer>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_56b47(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_75998(
        functor: *const maglev_MaglevReducer_BuildInt32Min_Lambda_4517_0371d<MaglevGraphOptimizer>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_4efc3(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_e951b(
        functor: *const maglev_MaglevReducer_BuildInt32Min_Lambda_4517_0371d<MaglevGraphBuilder>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_a0658(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_c3c3e(
        functor: *const maglev_MaglevReducer_BuildInt32Min_Lambda_4517_ce95b<MaglevGraphBuilder>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_928fe(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_4b9ff(
        functor: *const maglev_MaglevReducer_BuildInt32Min_Lambda_4517_ce95b<MaglevGraphOptimizer>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_6d6d5(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_50ad6(
        functor: *const MaglevReducer_BuildInt32Sign_Lambda_4527<MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_6cb36(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_7701e(
        functor: *const MaglevReducer_BuildInt32Sign_Lambda_4527<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_817dd(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_5bed1(
        functor: *const MaglevReducer_BuildInt32Sign_Lambda_4528<MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_5327a(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_82364(
        functor: *const MaglevReducer_BuildInt32Sign_Lambda_4528<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_dac5f(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_02a3b(
        functor: *const MaglevReducer_BuildInt32Sign_Lambda_call_Lambda_4534<
            MaglevGraphOptimizer,
            Subgraph_MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_fb114(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_40b35(
        functor: *const MaglevReducer_BuildInt32Sign_Lambda_call_Lambda_4534<
            MaglevGraphBuilder,
            Subgraph_MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_7736a(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_9f68c(
        functor: *const MaglevReducer_BuildInt32Sign_Lambda_call_Lambda_4535<
            MaglevGraphBuilder,
            Subgraph_MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_8bdff(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_c8404(
        functor: *const MaglevReducer_BuildInt32Sign_Lambda_call_Lambda_4535<
            MaglevGraphOptimizer,
            Subgraph_MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_892da(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_af770(
        functor: *const MaglevReducer_BuildFloat64Sign_Lambda_4546<MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_4e6f0(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_7fc4a(
        functor: *const MaglevReducer_BuildFloat64Sign_Lambda_4546<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_e391c(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_6368a(
        functor: *const MaglevReducer_BuildFloat64Sign_Lambda_4547<MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_a3a51(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_0e7b9(
        functor: *const MaglevReducer_BuildFloat64Sign_Lambda_4547<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_14c66(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_88a24(
        functor: *const MaglevReducer_BuildFloat64Sign_Lambda_call_Lambda_4553<
            MaglevGraphBuilder,
            Subgraph_MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_2ebc0(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_954c9(
        functor: *const MaglevReducer_BuildFloat64Sign_Lambda_call_Lambda_4553<
            MaglevGraphOptimizer,
            Subgraph_MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_a7f60(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_a6ed8(
        functor: *const MaglevReducer_BuildFloat64Sign_Lambda_call_Lambda_4556<MaglevGraphOptimizer>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_cb503(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_c65eb(
        functor: *const MaglevReducer_BuildFloat64Sign_Lambda_call_Lambda_4556<MaglevGraphBuilder>,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_c6c79(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_d96e9(
        functor: *const MaglevReducer_TryReduceStringPrototypeCharAt_Lambda_6767<
            MaglevGraphBuilder,
            Subgraph_MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_a9449(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_bb734(
        functor: *const MaglevReducer_TryReduceStringPrototypeCharAt_Lambda_6767<
            MaglevGraphOptimizer,
            Subgraph_MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_b5fc8(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_7f509(
        functor: *const MaglevReducer_TryReduceStringPrototypeCharAt_Lambda_6768<
            MaglevGraphOptimizer,
            Subgraph_MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_c6617(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_058e1(
        functor: *const MaglevReducer_TryReduceStringPrototypeCharAt_Lambda_6768<
            MaglevGraphBuilder,
            Subgraph_MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_d2bc1(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_efdae(
        functor: *const MaglevReducer_TryReduceStringPrototypeCharCodeAt_Lambda_6824<
            MaglevGraphOptimizer,
            Subgraph_MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_07a6e(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_02ca7(
        functor: *const MaglevReducer_TryReduceStringPrototypeCharCodeAt_Lambda_6824<
            MaglevGraphBuilder,
            Subgraph_MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_ce560(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_fd9f6(
        functor: *const MaglevReducer_TryReduceStringPrototypeCharCodeAt_Lambda_6825<
            MaglevGraphBuilder,
            Subgraph_MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_cfa08(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_e9ac4(
        functor: *const MaglevReducer_TryReduceStringPrototypeCharCodeAt_Lambda_6825<
            MaglevGraphOptimizer,
            Subgraph_MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_428e3(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_31116(
        functor: *const MaglevReducer_TryReduceStringPrototypeCodePointAt_Lambda_6873<
            MaglevGraphBuilder,
            Subgraph_MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_fc42d(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_183fc(
        functor: *const MaglevReducer_TryReduceStringPrototypeCodePointAt_Lambda_6873<
            MaglevGraphOptimizer,
            Subgraph_MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_0fa21(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_1e861(
        functor: *const MaglevReducer_TryReduceStringPrototypeCodePointAt_Lambda_6874<
            MaglevGraphBuilder,
            Subgraph_MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_9363a(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_4a8cf(
        functor: *const MaglevReducer_TryReduceStringPrototypeCodePointAt_Lambda_6874<
            MaglevGraphOptimizer,
            Subgraph_MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_e1afa(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_1cd57(
        functor: *const MaglevReducer_TryReduceStringPrototypeSlice_Lambda_6907<
            MaglevGraphOptimizer,
            Subgraph_MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_ec8df(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_e3491(
        functor: *const MaglevReducer_TryReduceStringPrototypeSlice_Lambda_6907<
            MaglevGraphBuilder,
            Subgraph_MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_e6802(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_2b65b(
        functor: *const MaglevReducer_TryReduceStringPrototypeSlice_Lambda_6908<
            MaglevGraphBuilder,
            Subgraph_MaglevGraphBuilder,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_ac2cf(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_1e568(
        functor: *const MaglevReducer_TryReduceStringPrototypeSlice_Lambda_6908<
            MaglevGraphOptimizer,
            Subgraph_MaglevGraphOptimizer,
        >,
    ) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_c187d(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_e9337(functor: *const MaglevGraphBuilder_Lambda_1172) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_d8b97(functor),
        }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_0a33b(functor: *const MaglevGraphBuilder_Lambda_1182) -> Self {
        Self {
            wrapped_func_ref_: crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
                unsafe fn(usize) -> ReduceResult,
            >::absl_new_Lambda_ref_void_Lambda_ref_111_f106d(functor),
        }
    }
}

impl FunctionRef<unsafe fn(usize, i32) -> ReduceResult> {
    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_32555(
        functor: *const MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11115,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_eae47::absl_new_Lambda_ref_void_Lambda_ref_111_28f0c(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_33dbf(
        functor: *const MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11137,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_eae47::absl_new_Lambda_ref_void_Lambda_ref_111_af6ab(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_ebbe4(
        functor: *const MaglevGraphOptimizer_VisitCall_Lambda_1724,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_eae47::absl_new_Lambda_ref_void_Lambda_ref_111_01fd4(functor) }
    }
}

impl base_FunctionRef_fn_4e4b8 {
    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_b8648(
        functor: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_97513::absl_new_Lambda_ref_void_Lambda_ref_111_474fd(functor) }
    }
}

impl base_FunctionRef_fn_84929 {
    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_50b7d(
        functor: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c8a8f::absl_new_Lambda_ref_void_Lambda_ref_111_0bfd0(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_97fcc(
        functor: *const MaglevGraphBuilder_TryReduceCollectionIteratorPrototypeNext_Lambda,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_c8a8f::absl_new_Lambda_ref_void_Lambda_ref_111_e643d(functor) }
    }

    #[inline]
    pub unsafe fn call_ValueNode_ptr(self, args: *mut ValueNode, args_2: *mut ValueNode) -> ReduceResult {
        self.wrapped_func_ref_.call_ValueNode_ptr(args, args_2)
    }
}

impl base_FunctionRef_fn_5e21f {
    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_ac45b(
        functor: *const WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_4df43::absl_new_Lambda_ref_void_Lambda_ref_111_5544e(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_38c98(
        functor: *const WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_4df43::absl_new_Lambda_ref_void_Lambda_ref_111_77d63(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_a2c3e(functor: *const StackMemory_IterateWasmFXRoots_Lambda) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_4df43::absl_new_Lambda_ref_void_Lambda_ref_111_3ea93(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_7c594(
        functor: *const GetBufferSizeAndAlignmentFor_Lambda<CanonicalValueType>,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_4df43::absl_new_Lambda_ref_void_Lambda_ref_111_adc33(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_cc54a(
        functor: *const GetBufferSizeAndAlignmentFor_Lambda<ValueType>,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_4df43::absl_new_Lambda_ref_void_Lambda_ref_111_59caf(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_d62ca(
        functor: *const TurboshaftGraphBuildingInterface_ContBind_Lambda,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_4df43::absl_new_Lambda_ref_void_Lambda_ref_111_276bc(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_25527(
        functor: *const TurboshaftGraphBuildingInterface_UnpackResumeReturns_Lambda,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_4df43::absl_new_Lambda_ref_void_Lambda_ref_111_6662f(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_7f5ed(
        functor: *const TurboshaftGraphBuildingInterface_Resume_Lambda,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_4df43::absl_new_Lambda_ref_void_Lambda_ref_111_bdcd3(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_42918(
        functor: *const TurboshaftGraphBuildingInterface_ResumeHandler_Lambda,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_4df43::absl_new_Lambda_ref_void_Lambda_ref_111_ffd55(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_74d67(
        functor: *const TurboshaftGraphBuildingInterface_Switch_Lambda,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_4df43::absl_new_Lambda_ref_void_Lambda_ref_111_d39dd(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_b2b5a(
        functor: *const TurboshaftGraphBuildingInterface_Suspend_Lambda_4531,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_4df43::absl_new_Lambda_ref_void_Lambda_ref_111_d0aa1(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_799d5(
        functor: *const TurboshaftGraphBuildingInterface_Suspend_Lambda_4544,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_4df43::absl_new_Lambda_ref_void_Lambda_ref_111_48e7d(functor) }
    }

    #[inline]
    pub unsafe fn call_usize(self, args: usize, args_2: i32) { self.wrapped_func_ref_.call_T_T_const(args, args_2); }
}

impl base_FunctionRef_fn_a13bc {
    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_159f3(
        functor: *const RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_Lambda,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_3f958::absl_new_Lambda_ref_void_Lambda_ref_111_418a3(functor) }
    }

    #[inline]
    pub unsafe fn base_new_Lambda_Lambda_ref_102_9376e(
        functor: *const RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_756,
    ) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_3f958::absl_new_Lambda_ref_void_Lambda_ref_111_1a8a7(functor) }
    }

    #[inline]
    pub unsafe fn call_Register(self, args: Register, args_2: Register) {
        self.wrapped_func_ref_.call_Register(args, args_2);
    }
}

impl<T: Copy> FunctionRef<unsafe fn(usize) -> T> {
    #[inline]
    pub unsafe fn call(self) -> T { self.wrapped_func_ref_.call() }
}

impl<T: Copy, U: Copy> FunctionRef<unsafe fn(usize, T) -> U> {
    #[inline]
    pub unsafe fn call_T(self, args: T) -> U { self.wrapped_func_ref_.absl_call_T_const_1d4c1(args) }
}

impl<T: Copy>
    FunctionRef<
        unsafe fn(
            *mut T,
            usize,
            usize,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
        ),
    >
{
    #[inline]
    pub unsafe fn call_JSFunctionRef(
        ret: *mut T,
        this: Self,
        args: JSFunctionRef,
        args_2: *mut ValueNode,
        args_3: *mut ValueNode,
        args_4: *mut ValueNode,
        args_5: *mut ValueNode,
        args_6: *mut ValueNode,
        args_7: *mut ValueNode,
    ) {
        crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef::<
            unsafe fn(
                *mut T,
                usize,
                usize,
                *mut ValueNode,
                *mut ValueNode,
                *mut ValueNode,
                *mut ValueNode,
                *mut ValueNode,
                *mut ValueNode,
            ),
        >::call_JSFunctionRef(ret, this.wrapped_func_ref_, args, args_2, args_3, args_4, args_5, args_6, args_7);
    }
}

impl FunctionRef<unsafe fn(usize, u32)> {
    #[inline]
    pub unsafe fn call_u32(self, args: u32) { self.wrapped_func_ref_.absl_call_T_const_05d7b(args); }
}
