// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/std-object-sizes.h

use crate::lib::__memory::shared_ptr::{shared_ptr_WasmWrapperHandle, weak_ptr_WasmWrapperHandle};
use crate::lib::__vector::vector::{vector_string, vector_usize};
use crate::lib::string::string;
use crate::src::base::unique_array::UniqueArray_CallSiteFeedback;
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_AsyncCompileJob, unique_ptr_DebugSideTable, unique_ptr_IsolateInfo, unique_ptr_NativeModuleInfo,
    unique_ptr_QueueImpl, unique_ptr_WasmCode,
};
use crate::src::copies::lib::__utility::pair::pair_u32_u32;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_Entry_37bb5, vector_CachedDebuggingCode, vector_CanonicalTypeIndex, vector_CodeSpaceData,
    vector_NameMap, vector_TypeDefinition, vector_UniqueArray_i8, vector_Value, vector_WasmCompilationUnit,
    vector_WasmDataSegment, vector_WasmElemSegment, vector_WasmExport, vector_WasmFunction, vector_WasmGlobal,
    vector_WasmImport, vector_WasmMemory, vector_WasmStringRefLiteral, vector_WasmTable, vector_WasmTag,
    vector_WeakScriptHandle, vector_WireBytesRef, vector_i32, vector_pair_u32_CallTargetVector, vector_pair_u32_u32,
    vector_pair_u32_u8, vector_u32, vector_unique_ptr_QueueImpl, vector_unique_ptr_WasmCode,
};
use crate::src::copies::lib::map::{
    CompilationPriorities, map_u32_8547, map_u32_NameMap, map_u32_WireBytesRef, map_u32_string,
    map_u32_vector_UniqueArray_i8, map_u32_vector_pair_u32_u8, map_usize_WasmCode_ptr, map_usize_unique_ptr_WasmCode,
};
use crate::src::copies::lib::unordered_map::{
    BranchHintInfo, unordered_map_08be, unordered_map_8abc, unordered_map_9650,
    unordered_map_Isolate_ptr_PerIsolateDebugData, unordered_map_Isolate_ptr_a0ef, unordered_map_Isolate_ptr_ab09,
    unordered_map_NativeModule_ptr_9eca, unordered_map_NativeModule_ptr_b21d, unordered_map_NativeModule_ptr_c2ff,
    unordered_map_a457, unordered_map_i32_vector_i32, unordered_map_u32_FunctionTypeFeedback, unordered_map_u32_u32,
    unordered_map_u32_vector_u32,
};
use crate::src::copies::lib::unordered_set::{
    unordered_set_29da, unordered_set_CanonicalGroup_470c, unordered_set_Isolate_ptr, unordered_set_NativeModule_ptr,
    unordered_set_WasmCode_ptr, unordered_set_shared_ptr_WasmWrapperHandle, unordered_set_u32,
};
use crate::src::execution::isolate::Isolate;
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalGroup, TypeCanonicalizer_CanonicalSingletonGroup};
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::module_compiler::AsyncCompileJob;
use crate::src::wasm::value_type::CanonicalTypeIndex;
use crate::src::wasm::wasm_code_manager::{NativeModule, NativeModule_CodeSpaceData, WasmCode};
use crate::src::wasm::wasm_debug::{
    DebugInfoImpl_CachedDebuggingCode, DebugInfoImpl_PerIsolateDebugData, DebugSideTable_Entry,
    DebugSideTable_Entry_Value,
};
use crate::src::wasm::wasm_engine::{WasmEngine_IsolateInfo_CodeToLogPerModule, WasmGCForegroundTask, WeakScriptHandle};
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_module::{
    CallSiteFeedback, CompilationPriority, FunctionTypeFeedback, NameMap, TypeDefinition, WasmDataSegment,
    WasmElemSegment, WasmExport, WasmFunction, WasmGlobal, WasmImport, WasmMemory, WasmStringRefLiteral, WasmTable,
    WasmTag, WireBytesRef,
};
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;

#[inline]
pub unsafe fn ContentSize_i32(vector: *const vector_i32) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_i32::capacity(vector).wrapping_mul(size_of::<i32>())
}

#[inline]
pub unsafe fn ContentSize_pair_u32_u32(vector: *const vector_pair_u32_u32) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_pair_u32_u32::capacity(vector).wrapping_mul(size_of::<pair_u32_u32>())
}

#[inline]
pub unsafe fn ContentSize_string(vector: *const vector_string) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_string::__Cr_capacity_const_e1e9f(vector).wrapping_mul(size_of::<string>())
}

#[inline]
pub unsafe fn ContentSize_unique_ptr_QueueImpl(vector: *const vector_unique_ptr_QueueImpl) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_unique_ptr_QueueImpl::capacity(vector).wrapping_mul(size_of::<unique_ptr_QueueImpl>())
}

#[inline]
pub unsafe fn ContentSize_unique_ptr_WasmCode(vector: *const vector_unique_ptr_WasmCode) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_unique_ptr_WasmCode::capacity(vector).wrapping_mul(size_of::<unique_ptr_WasmCode>())
}

#[inline]
pub unsafe fn ContentSize_usize(vector: *const vector_usize) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_usize::__Cr_capacity_const_95a47(vector).wrapping_mul(size_of::<usize>())
}

#[inline]
pub unsafe fn ContentSize_WeakScriptHandle(vector: *const vector_WeakScriptHandle) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_WeakScriptHandle::capacity(vector).wrapping_mul(size_of::<WeakScriptHandle>())
}

#[inline]
pub unsafe fn ContentSize_NameMap(vector: *const vector_NameMap) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_NameMap::capacity(vector).wrapping_mul(size_of::<NameMap>())
}

#[inline]
pub unsafe fn ContentSize_CanonicalTypeIndex(vector: *const vector_CanonicalTypeIndex) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_CanonicalTypeIndex::capacity(vector).wrapping_mul(size_of::<CanonicalTypeIndex>())
}

#[inline]
pub unsafe fn ContentSize_CachedDebuggingCode(vector: *const vector_CachedDebuggingCode) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_CachedDebuggingCode::capacity(vector).wrapping_mul(size_of::<DebugInfoImpl_CachedDebuggingCode>())
}

#[inline]
pub unsafe fn ContentSize_Value(vector: *const vector_Value) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_Value::capacity(vector).wrapping_mul(size_of::<DebugSideTable_Entry_Value>())
}

#[inline]
pub unsafe fn ContentSize_Entry(vector: *const __Cr_vector_Entry_37bb5) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    __Cr_vector_Entry_37bb5::capacity(vector).wrapping_mul(size_of::<DebugSideTable_Entry>())
}

#[inline]
pub unsafe fn ContentSize_CodeSpaceData(vector: *const vector_CodeSpaceData) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_CodeSpaceData::capacity(vector).wrapping_mul(size_of::<NativeModule_CodeSpaceData>())
}

#[inline]
pub unsafe fn ContentSize_TypeDefinition(vector: *const vector_TypeDefinition) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_TypeDefinition::capacity(vector).wrapping_mul(size_of::<TypeDefinition>())
}

#[inline]
pub unsafe fn ContentSize_WasmCompilationUnit(vector: *const vector_WasmCompilationUnit) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_WasmCompilationUnit::capacity(vector).wrapping_mul(size_of::<WasmCompilationUnit>())
}

#[inline]
pub unsafe fn ContentSize_WasmDataSegment(vector: *const vector_WasmDataSegment) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_WasmDataSegment::capacity(vector).wrapping_mul(size_of::<WasmDataSegment>())
}

#[inline]
pub unsafe fn ContentSize_WasmElemSegment(vector: *const vector_WasmElemSegment) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_WasmElemSegment::capacity(vector).wrapping_mul(size_of::<WasmElemSegment>())
}

#[inline]
pub unsafe fn ContentSize_WasmExport(vector: *const vector_WasmExport) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_WasmExport::capacity(vector).wrapping_mul(size_of::<WasmExport>())
}

#[inline]
pub unsafe fn ContentSize_WasmFunction(vector: *const vector_WasmFunction) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_WasmFunction::capacity(vector).wrapping_mul(size_of::<WasmFunction>())
}

#[inline]
pub unsafe fn ContentSize_WasmGlobal(vector: *const vector_WasmGlobal) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_WasmGlobal::capacity(vector).wrapping_mul(size_of::<WasmGlobal>())
}

#[inline]
pub unsafe fn ContentSize_WasmImport(vector: *const vector_WasmImport) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_WasmImport::capacity(vector).wrapping_mul(size_of::<WasmImport>())
}

#[inline]
pub unsafe fn ContentSize_WasmMemory(vector: *const vector_WasmMemory) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_WasmMemory::capacity(vector).wrapping_mul(size_of::<WasmMemory>())
}

#[inline]
pub unsafe fn ContentSize_WasmStringRefLiteral(vector: *const vector_WasmStringRefLiteral) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_WasmStringRefLiteral::capacity(vector).wrapping_mul(size_of::<WasmStringRefLiteral>())
}

#[inline]
pub unsafe fn ContentSize_WasmTable(vector: *const vector_WasmTable) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_WasmTable::capacity(vector).wrapping_mul(size_of::<WasmTable>())
}

#[inline]
pub unsafe fn ContentSize_WasmTag(vector: *const vector_WasmTag) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_WasmTag::capacity(vector).wrapping_mul(size_of::<WasmTag>())
}

#[inline]
pub unsafe fn ContentSize_WireBytesRef(vector: *const vector_WireBytesRef) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector_WireBytesRef::capacity(vector).wrapping_mul(size_of::<WireBytesRef>())
}

#[inline]
pub unsafe fn ContentSize_CallSiteFeedback(vector: *const UniqueArray_CallSiteFeedback) -> usize {
    UniqueArray_CallSiteFeedback::size(vector).wrapping_mul(size_of::<CallSiteFeedback>())
}

#[inline]
pub unsafe fn ContentSize_u32_string(map: *const map_u32_string) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    map_u32_string::size(map).wrapping_mul(size_of::<u32>() + size_of::<string>() + 2 * size_of::<*mut rt::c_void>())
}

#[inline]
pub unsafe fn ContentSize_u32_vector_pair_u32_u8(map: *const map_u32_vector_pair_u32_u8) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    map_u32_vector_pair_u32_u8::size(map)
        .wrapping_mul(size_of::<u32>() + size_of::<vector_pair_u32_u8>() + 2 * size_of::<*mut rt::c_void>())
}

#[inline]
pub unsafe fn ContentSize_u32_b01b(map: *const map_u32_8547) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    map_u32_8547::size(map).wrapping_mul(
        size_of::<u32>() + size_of::<vector_pair_u32_CallTargetVector>() + 2 * size_of::<*mut rt::c_void>(),
    )
}

#[inline]
pub unsafe fn ContentSize_u32_vector_UniqueArray_i8(map: *const map_u32_vector_UniqueArray_i8) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    map_u32_vector_UniqueArray_i8::size(map)
        .wrapping_mul(size_of::<u32>() + size_of::<vector_UniqueArray_i8>() + 2 * size_of::<*mut rt::c_void>())
}

#[inline]
pub unsafe fn ContentSize_u32_NameMap(map: *const map_u32_NameMap) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    map_u32_NameMap::size(map).wrapping_mul(size_of::<u32>() + size_of::<NameMap>() + 2 * size_of::<*mut rt::c_void>())
}

#[inline]
pub unsafe fn ContentSize_u32_CompilationPriority(map: *const CompilationPriorities) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    CompilationPriorities::size(map)
        .wrapping_mul(size_of::<u32>() + size_of::<CompilationPriority>() + 2 * size_of::<*mut rt::c_void>())
}

#[inline]
pub unsafe fn ContentSize_u32_WireBytesRef(map: *const map_u32_WireBytesRef) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    map_u32_WireBytesRef::size(map)
        .wrapping_mul(size_of::<u32>() + size_of::<WireBytesRef>() + 2 * size_of::<*mut rt::c_void>())
}

#[inline]
pub unsafe fn ContentSize_usize_unique_ptr_WasmCode(map: *const map_usize_unique_ptr_WasmCode) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    map_usize_unique_ptr_WasmCode::size(map)
        .wrapping_mul(size_of::<usize>() + size_of::<unique_ptr_WasmCode>() + 2 * size_of::<*mut rt::c_void>())
}

#[inline]
pub unsafe fn ContentSize_usize_WasmCode_ptr(map: *const map_usize_WasmCode_ptr) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    map_usize_WasmCode_ptr::size(map)
        .wrapping_mul(size_of::<usize>() + size_of::<*mut WasmCode>() + 2 * size_of::<*mut rt::c_void>())
}

#[inline]
pub unsafe fn ContentSize_5c16(map: *const unordered_map_9650) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_map_9650::size(map).wrapping_mul(
        size_of::<*const WasmCode>() + size_of::<unique_ptr_DebugSideTable>() + 2 * size_of::<*mut rt::c_void>(),
    );
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_i32_vector_i32_hash_i32(map: *const unordered_map_i32_vector_i32) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_map_i32_vector_i32::size(map)
        .wrapping_mul(size_of::<i32>() + size_of::<vector_i32>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_u32_vector_u32_hash_u32(map: *const unordered_map_u32_vector_u32) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_map_u32_vector_u32::size(map)
        .wrapping_mul(size_of::<u32>() + size_of::<vector_u32>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_u32_u32_hash_u32(map: *const unordered_map_u32_u32) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_map_u32_u32::size(map)
        .wrapping_mul(size_of::<u32>() + size_of::<u32>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_u32_BranchHintMap_hash_u32(map: *const BranchHintInfo) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = BranchHintInfo::size(map)
        .wrapping_mul(size_of::<u32>() + size_of::<BranchHintMap>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_u32_5487(map: *const unordered_map_u32_FunctionTypeFeedback) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_map_u32_FunctionTypeFeedback::size(map)
        .wrapping_mul(size_of::<u32>() + size_of::<FunctionTypeFeedback>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_Isolate_ptr_173b(map: *const unordered_map_Isolate_ptr_ab09) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_map_Isolate_ptr_ab09::size(map).wrapping_mul(
        size_of::<*mut Isolate>() + size_of::<unique_ptr_IsolateInfo>() + 2 * size_of::<*mut rt::c_void>(),
    );
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_Isolate_ptr_74d3(map: *const unordered_map_Isolate_ptr_a0ef) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_map_Isolate_ptr_a0ef::size(map).wrapping_mul(
        size_of::<*mut Isolate>() + size_of::<*mut WasmGCForegroundTask>() + 2 * size_of::<*mut rt::c_void>(),
    );
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_Isolate_ptr_9b0a(map: *const unordered_map_Isolate_ptr_PerIsolateDebugData) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_map_Isolate_ptr_PerIsolateDebugData::size(map).wrapping_mul(
        size_of::<*mut Isolate>() + size_of::<DebugInfoImpl_PerIsolateDebugData>() + 2 * size_of::<*mut rt::c_void>(),
    );
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_a3ae(map: *const unordered_map_08be) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_map_08be::size(map).wrapping_mul(
        size_of::<*mut AsyncCompileJob>() + size_of::<unique_ptr_AsyncCompileJob>() + 2 * size_of::<*mut rt::c_void>(),
    );
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_aa9f(map: *const unordered_map_a457) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_map_a457::size(map).wrapping_mul(
        size_of::<ImportWrapperCacheKey>() + size_of::<weak_ptr_WasmWrapperHandle>() + 2 * size_of::<*mut rt::c_void>(),
    );
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_NativeModule_ptr_93c8(map: *const unordered_map_NativeModule_ptr_9eca) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_map_NativeModule_ptr_9eca::size(map).wrapping_mul(
        size_of::<*mut NativeModule>() + size_of::<unique_ptr_NativeModuleInfo>() + 2 * size_of::<*mut rt::c_void>(),
    );
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_NativeModule_ptr_38af(map: *const unordered_map_NativeModule_ptr_c2ff) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_map_NativeModule_ptr_c2ff::size(map).wrapping_mul(
        size_of::<*mut NativeModule>() + size_of::<vector_WeakScriptHandle>() + 2 * size_of::<*mut rt::c_void>(),
    );
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_NativeModule_ptr_a124(map: *const unordered_map_NativeModule_ptr_b21d) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_map_NativeModule_ptr_b21d::size(map).wrapping_mul(
        size_of::<*mut NativeModule>()
            + size_of::<WasmEngine_IsolateInfo_CodeToLogPerModule>()
            + 2 * size_of::<*mut rt::c_void>(),
    );
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_bf32(map: *const unordered_map_8abc) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_map_8abc::size(map).wrapping_mul(
        size_of::<StackEntryWrapperCacheKey>()
            + size_of::<weak_ptr_WasmWrapperHandle>()
            + 2 * size_of::<*mut rt::c_void>(),
    );
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_1bda(set: *const unordered_set_shared_ptr_WasmWrapperHandle) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_set_shared_ptr_WasmWrapperHandle::size(set)
        .wrapping_mul(size_of::<shared_ptr_WasmWrapperHandle>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_u32_hash_u32(set: *const unordered_set_u32) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_set_u32::size(set).wrapping_mul(size_of::<u32>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_Isolate_ptr_hash_Isolate_ptr(set: *const unordered_set_Isolate_ptr) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize =
        unordered_set_Isolate_ptr::size(set).wrapping_mul(size_of::<*mut Isolate>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_NativeModule_ptr_03d0(set: *const unordered_set_NativeModule_ptr) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_set_NativeModule_ptr::size(set)
        .wrapping_mul(size_of::<*mut NativeModule>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_CanonicalGroup_2440(set: *const unordered_set_CanonicalGroup_470c) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_set_CanonicalGroup_470c::size(set)
        .wrapping_mul(size_of::<TypeCanonicalizer_CanonicalGroup>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_3a1d(set: *const unordered_set_29da) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_set_29da::size(set)
        .wrapping_mul(size_of::<TypeCanonicalizer_CanonicalSingletonGroup>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_WasmCode_ptr_hash_WasmCode_ptr(set: *const unordered_set_WasmCode_ptr) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw: usize = unordered_set_WasmCode_ptr::size(set)
        .wrapping_mul(size_of::<*mut WasmCode>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}
