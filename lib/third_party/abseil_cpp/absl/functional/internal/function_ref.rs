// Copyright 2019 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/functional/internal/function_ref.h

use crate::copies::lib::__functional::invoke::{
    __Cr_invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_28_a6725,
    __Cr_invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_28_be3a1, invoke_Lambda_ref_81d3,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashKey;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::AssertHashEqConsistentImpl_Lambda;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::StatusRep_ToString_Lambda;
use crate::third_party::abseil_cpp::absl::status::status_builder::StatusBuilder_SetCode_Lambda;
#[cfg(feature = "unittests")]
use crate::lib::__functional::invoke::{
    __Cr_invoke_Lambda_ref_FormatRawSink_ref_usize_ref_string_v_0e771,
    __Cr_invoke_Lambda_ref_FormatRawSink_ref_usize_ref_string_v_7f25b,
    __Cr_invoke_Lambda_ref_FormatRawSink_ref_usize_ref_string_v_f337f,
    __Cr_invoke_Lambda_ref_FormatRawSink_ref_usize_ref_string_v_fe12f, __Cr_invoke_T_usize_ref_28_a4bdb,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    internal_AggregateOfImpl_090a7, internal_AggregateOfImpl_3fc51, internal_AggregateOfImpl_59aa1,
    internal_AggregateOfImpl_5d043,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    internal_AggregatePrinter_PrintCorpusValue_Lambda_324_4b23f,
    internal_AggregatePrinter_PrintCorpusValue_Lambda_324_8de3b,
    internal_AggregatePrinter_PrintCorpusValue_Lambda_324_98d15,
    internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1,
};
#[cfg(feature = "v8")]
use crate::lib::__functional::invoke::{
    __Cr_invoke_Lambda_ref_28_0183b, __Cr_invoke_Lambda_ref_28_0ce6b, __Cr_invoke_Lambda_ref_28_11521,
    __Cr_invoke_Lambda_ref_28_13c93, __Cr_invoke_Lambda_ref_28_146cf, __Cr_invoke_Lambda_ref_28_1713f,
    __Cr_invoke_Lambda_ref_28_2e01b, __Cr_invoke_Lambda_ref_28_3c8d9, __Cr_invoke_Lambda_ref_28_3ddd3,
    __Cr_invoke_Lambda_ref_28_545eb, __Cr_invoke_Lambda_ref_28_55613, __Cr_invoke_Lambda_ref_28_577ab,
    __Cr_invoke_Lambda_ref_28_6e275, __Cr_invoke_Lambda_ref_28_6ee8b, __Cr_invoke_Lambda_ref_28_79549,
    __Cr_invoke_Lambda_ref_28_8cecf, __Cr_invoke_Lambda_ref_28_9847b, __Cr_invoke_Lambda_ref_28_a3f87,
    __Cr_invoke_Lambda_ref_28_a849b, __Cr_invoke_Lambda_ref_28_c268d, __Cr_invoke_Lambda_ref_28_c9c2b,
    __Cr_invoke_Lambda_ref_28_cb68d, __Cr_invoke_Lambda_ref_28_cbecf, __Cr_invoke_Lambda_ref_28_d21a3,
    __Cr_invoke_Lambda_ref_28_d3659, __Cr_invoke_Lambda_ref_28_fbf39,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_28_b899f, __Cr_invoke_Lambda_ref_BranchBuilder_ref_28_c44ef,
    __Cr_invoke_T_usize_ref_28_88947, __Cr_invoke_T_usize_ref_28_a6765, __Cr_invoke_T_usize_ref_28_b080b,
    __Cr_invoke_T_usize_ref_28_cd7f5, __Cr_invoke_T_usize_ref_28_e381d,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::V;
#[cfg(feature = "v8")]
use crate::src::heap::factory_base::FactoryBase_NewJSDispatchHandle_Lambda;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{
    MaglevGraphBuilder, MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14129,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14134,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14135, MaglevGraphBuilder_TryBuildNamedAccess_Lambda,
    MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6385,
    MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6389,
    MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6390, Subgraph_MaglevGraphBuilder,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_optimizer::{MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::Node;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{
    BranchResult, MaglevReducer_BuildFloat64Sign_Lambda_4546, MaglevReducer_BuildFloat64Sign_Lambda_call_Lambda_4553,
    MaglevReducer_BuildFloat64Sign_Lambda_call_Lambda_4556, MaglevReducer_BuildInt32Sign_Lambda_4527,
    MaglevReducer_BuildInt32Sign_Lambda_call_Lambda_4534, MaglevReducer_BuildInt32Sign_Lambda_call_Lambda_4535,
    MaglevReducer_MaglevGraphBuilder_BranchBuilder, MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
    MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
    MaglevReducer_TryReduceStringPrototypeCharAt_Lambda_6768,
    MaglevReducer_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
    MaglevReducer_TryReduceStringPrototypeCodePointAt_Lambda_6874,
    MaglevReducer_TryReduceStringPrototypeSlice_Lambda_6907, ReduceResult,
    maglev_MaglevReducer_BuildInt32Max_Lambda_4503_18665, maglev_MaglevReducer_BuildInt32Max_Lambda_4503_390b3,
    maglev_MaglevReducer_BuildInt32Min_Lambda_4517_0371d, maglev_MaglevReducer_BuildInt32Min_Lambda_4517_ce95b,
    maglev_MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f7d59,
    maglev_MaglevReducer_TryWithArrayIterationArgs_Lambda_call_Lambda_1122_1e931,
    maglev_MaglevReducer_TryWithArrayIterationArgs_Lambda_call_Lambda_1122_81c59,
};
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object_Hasher;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEq_Hash;

/// Like a void* that can handle function pointers as well. The standard does not
/// allow function pointers to round-trip through void*, but void(*)() is fine.
///
/// Note: It's important that this class remains trivial and is the same size as
/// a pointer, since this allows the compiler to perform tail-call optimizations
/// when the underlying function is a callable object with a matching signature.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VoidPtr {
    pub obj: *const rt::c_void,
}

impl VoidPtr {
    #[inline(always)]
    pub unsafe fn fun(&self) -> *mut Option<unsafe extern "C" fn()> {
        &raw const *self as *mut Option<unsafe extern "C" fn()>
    }
}

pub unsafe fn InvokeObject_Lambda_ref_void_854c_plain(
    p0: usize,
    p1: basic_string_view<i8, char_traits_i8>,
    p2: *const Cord,
) {
    InvokeObject_Lambda_ref_void_854c(rt::same_bytes(p0), p1, p2)
}

///
/// InvokeObject and InvokeFunction provide static "Invoke" functions that can be
/// used as Invokers for objects or functions respectively.
///
/// static_cast<R> handles the case the return type is void.
pub unsafe fn InvokeObject_Lambda_ref_void_854c(
    ptr: VoidPtr,
    args: basic_string_view<i8, char_traits_i8>,
    args_3: *const Cord,
) {
    __Cr_invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_28_a6725(
        ptr.obj as *mut StatusRep_ToString_Lambda,
        args,
        args_3,
    );
}

pub unsafe fn InvokeObject_Lambda_ref_void_519c_plain(
    p0: usize,
    p1: basic_string_view<i8, char_traits_i8>,
    p2: *const Cord,
) {
    InvokeObject_Lambda_ref_void_519c(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn InvokeObject_Lambda_ref_void_519c(
    ptr: VoidPtr,
    args: basic_string_view<i8, char_traits_i8>,
    args_3: *const Cord,
) {
    __Cr_invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_28_be3a1(
        ptr.obj as *mut StatusBuilder_SetCode_Lambda,
        args,
        args_3,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_3fb7b<
    T: Copy,
    const N: i32,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    ptr: VoidPtr,
    args: FormatRawSink,
    args_3: usize,
    args_4: basic_string_view<i8, char_traits_i8>,
) {
    __Cr_invoke_Lambda_ref_FormatRawSink_ref_usize_ref_string_v_7f25b::<T, N, U, V, W, X, Y, Z>(
        ptr.obj
            as *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_98d15<
                internal_AggregateOfImpl_090a7<T, N, U, V, W, X, Y, Z>,
                U,
                V,
            >,
        args,
        args_3,
        args_4,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_2d677<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
>(
    ptr: VoidPtr,
    args: FormatRawSink,
    args_3: usize,
    args_4: basic_string_view<i8, char_traits_i8>,
) {
    __Cr_invoke_Lambda_ref_FormatRawSink_ref_usize_ref_string_v_f337f::<T, U, V, W, X, Y, Z, T2, T2_2>(
        ptr.obj
            as *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_8de3b<
                internal_AggregateOfImpl_3fc51<T, 0, U, V, W, X, Y, Z, T2, T2_2>,
                U,
                V,
                W,
            >,
        args,
        args_3,
        args_4,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_ce603<
    T: Copy,
    const N: i32,
    U: Copy,
    V: Copy,
>(
    ptr: VoidPtr,
    args: FormatRawSink,
    args_3: usize,
    args_4: basic_string_view<i8, char_traits_i8>,
) {
    __Cr_invoke_Lambda_ref_FormatRawSink_ref_usize_ref_string_v_0e771::<T, N, U, V>(
        ptr.obj
            as *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
                internal_AggregateOfImpl_5d043<T, N, U, V>,
                U,
            >,
        args,
        args_3,
        args_4,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_FormatRawSink_usize_string_view_73_4efc1<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    ptr: VoidPtr,
    args: FormatRawSink,
    args_3: usize,
    args_4: basic_string_view<i8, char_traits_i8>,
) {
    __Cr_invoke_Lambda_ref_FormatRawSink_ref_usize_ref_string_v_fe12f::<T, U, V, W, X, Y, Z>(
        ptr.obj
            as *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_4b23f<
                internal_AggregateOfImpl_59aa1<T, 0, U, V, W, X, Y, Z>,
                U,
                V,
                W,
                X,
            >,
        args,
        args_3,
        args_4,
    );
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_usize_73_06c21<T: Copy>(ptr: VoidPtr, args: usize) -> usize {
    __Cr_invoke_T_usize_ref_28_b080b::<T>(
        ptr.obj as *mut HashKey<HashEq_Hash<*const T>, *const T, true, 0, *const T>,
        args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_usize_73_7a53b<T: Copy, U: Copy>(
    ptr: VoidPtr,
    args: usize,
) -> usize {
    __Cr_invoke_T_usize_ref_28_cd7f5::<T, U>(ptr.obj as *mut HashKey<HashEq_Hash<T>, *mut U, true, 0, *mut U>, args)
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_usize_73_13d23<T: Copy, U: Copy>(
    ptr: VoidPtr,
    args: usize,
) -> usize {
    __Cr_invoke_T_usize_ref_28_e381d::<T, U>(
        ptr.obj as *mut HashKey<HashEq_Hash<*mut T>, *mut U, true, 0, *mut U>,
        args,
    )
}

#[cfg(feature = "unittests")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_usize_73_44845<T: Copy>(ptr: VoidPtr, args: usize) -> usize {
    __Cr_invoke_T_usize_ref_28_a4bdb::<T>(
        ptr.obj
            as *mut HashKey<
                Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                true,
                0,
                *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_usize_73_67971<T: Copy>(ptr: VoidPtr, args: usize) -> usize {
    __Cr_invoke_T_usize_ref_28_88947::<T>(ptr.obj as *mut HashKey<Hash<V<T>>, V<T>, true, 0, V<T>>, args)
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_usize_73_58561<T: Copy>(ptr: VoidPtr, args: usize) -> usize {
    __Cr_invoke_T_usize_ref_28_a6765::<T>(
        ptr.obj
            as *mut HashKey<
                Object_Hasher,
                internal_Tagged_c3d49<T, Tagged_HeapObject>,
                false,
                8,
                internal_Tagged_c3d49<T, Tagged_HeapObject>,
            >,
        args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_fc717<T: Copy>(ptr: VoidPtr) -> bool {
    __Cr_invoke_Lambda_ref_28_cbecf::<T>(ptr.obj as *const FactoryBase_NewJSDispatchHandle_Lambda<T>)
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_BranchBuilder_ref_73_416cb<const N: u8>(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_28_b899f::<N>(
        ptr.obj as *const MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14129<N>,
        args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_6da79<const N: u8>(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(
        &raw mut (*__Cr_invoke_Lambda_ref_28_1713f::<N>(
            ptr.obj as *const MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14134<N>,
        ))
        .base
        .base
        .base
        .base
        .base,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_2330f<const N: u8>(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(__Cr_invoke_Lambda_ref_28_6e275::<N>(
        ptr.obj as *const MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14135<N>,
    ) as *mut Node)
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_69831<T: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_3ddd3::<T>(ptr.obj as *const MaglevGraphBuilder_TryBuildNamedAccess_Lambda<*mut T>)
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_BranchBuilder_ref_73_e6221<T: Copy>(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_28_c44ef::<T>(
        ptr.obj as *const MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6385<*mut T>,
        args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_8d57d<T: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_79549::<T>(
        ptr.obj as *const MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6389<*mut T>,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_daa5d<T: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_fbf39::<T>(
        ptr.obj as *const MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6390<*mut T>,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_d63ad<T: Copy, U: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_c268d::<T, U>(
        ptr.obj as *const maglev_MaglevReducer_TryWithArrayIterationArgs_Lambda_call_Lambda_1122_1e931<T, U>,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_8917d<T: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_545eb::<T>(
        ptr.obj
            as *const maglev_MaglevReducer_TryWithArrayIterationArgs_Lambda_call_Lambda_1122_81c59<
                MaglevGraphOptimizer,
                T,
                Subgraph_MaglevGraphOptimizer,
            >,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_883f7<T: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_0ce6b::<T>(
        ptr.obj
            as *const maglev_MaglevReducer_TryWithArrayIterationArgs_Lambda_call_Lambda_1122_81c59<
                MaglevGraphBuilder,
                T,
                Subgraph_MaglevGraphBuilder,
            >,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_c033b<T: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_13c93::<T>(
        ptr.obj as *const maglev_MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f7d59<T>,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_8260d<T: Copy, U: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_d3659::<T, U>(
        ptr.obj as *const MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379<T, U>,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_2bf7f<T: Copy, U: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_d21a3::<T, U>(
        ptr.obj as *const MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383<T, U>,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_553fb<T: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_146cf::<T>(ptr.obj as *const maglev_MaglevReducer_BuildInt32Max_Lambda_4503_390b3<T>)
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_273c3<T: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_55613::<T>(ptr.obj as *const maglev_MaglevReducer_BuildInt32Max_Lambda_4503_18665<T>)
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_74867<T: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_577ab::<T>(ptr.obj as *const maglev_MaglevReducer_BuildInt32Min_Lambda_4517_0371d<T>)
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_4cb01<T: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_a3f87::<T>(ptr.obj as *const maglev_MaglevReducer_BuildInt32Min_Lambda_4517_ce95b<T>)
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_6d3ad<T: Copy, U: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_a849b::<T, U>(ptr.obj as *const MaglevReducer_BuildInt32Sign_Lambda_4527<T, U>)
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_f5153<T: Copy, U: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_cb68d::<T, U>(
        ptr.obj as *const MaglevReducer_BuildInt32Sign_Lambda_call_Lambda_4534<T, U>,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_5f75f<T: Copy, U: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_3c8d9::<T, U>(
        ptr.obj as *const MaglevReducer_BuildInt32Sign_Lambda_call_Lambda_4535<T, U>,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_9af4f<T: Copy, U: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_11521::<T, U>(ptr.obj as *const MaglevReducer_BuildFloat64Sign_Lambda_4546<T, U>)
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_1cb57<T: Copy, U: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_2e01b::<T, U>(
        ptr.obj as *const MaglevReducer_BuildFloat64Sign_Lambda_call_Lambda_4553<T, U>,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_02925<T: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_0183b::<T>(ptr.obj as *const MaglevReducer_BuildFloat64Sign_Lambda_call_Lambda_4556<T>)
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_dfa5f<T: Copy, U: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_6ee8b::<T, U>(
        ptr.obj as *const MaglevReducer_TryReduceStringPrototypeCharAt_Lambda_6768<T, U>,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_a0291<T: Copy, U: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_8cecf::<T, U>(
        ptr.obj as *const MaglevReducer_TryReduceStringPrototypeCharCodeAt_Lambda_6825<T, U>,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_56625<T: Copy, U: Copy>(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_28_9847b::<T, U>(
        ptr.obj as *const MaglevReducer_TryReduceStringPrototypeCodePointAt_Lambda_6874<T, U>,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn functional_internal_InvokeObject_VoidPtr_73_9bc07<T: Copy, U: Copy>(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(__Cr_invoke_Lambda_ref_28_c9c2b::<T, U>(
        ptr.obj as *const MaglevReducer_TryReduceStringPrototypeSlice_Lambda_6907<T, U>,
    ) as *mut Node)
}

pub unsafe fn InvokeObject_Lambda_ref_void_3473_plain(p0: usize, p1: *const ctrl_t, p2: *mut rt::c_void) {
    InvokeObject_Lambda_ref_void_3473(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn InvokeObject_Lambda_ref_void_3473(ptr: VoidPtr, args: *const ctrl_t, args_3: *mut rt::c_void) {
    invoke_Lambda_ref_81d3(ptr.obj as *const AssertHashEqConsistentImpl_Lambda, args, args_3);
}
