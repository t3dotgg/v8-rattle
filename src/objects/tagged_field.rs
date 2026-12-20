// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-field-inl.h, src/objects/tagged-field.h

use crate::lib::__atomic::atomic::{__atomic_base_u32_0, atomic_u32};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::src::base::atomic_utils::AsAtomic32;
use crate::src::base::memory::{
    ReadUnalignedValue_Float64_i8_ptr, ReadUnalignedValue_usize_i8_ptr, WriteUnalignedValue_Float64_i8_ptr,
    WriteUnalignedValue_usize_i8_ptr,
};
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::common::globals::RelaxedStoreTag;
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, TrustedSpaceCompressionScheme, V8HeapCompressionScheme};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::numbers::hash_seed::HashSeed_Data;
use crate::src::objects::call_site_info::CallSiteInfo_Flags;
use crate::src::objects::debug_objects::{DebugInfo_DebuggerHints, DebugInfo_Flags, StackFrameInfo_Flags};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::js_date_time_format::JSDateTimeFormat_Flags;
use crate::src::objects::js_display_names::JSDisplayNames_Flags;
use crate::src::objects::js_disposable_stack::JSDisposableStackBase_Status;
use crate::src::objects::js_duration_format::{JSDurationFormat_DisplayFlags, JSDurationFormat_StyleFlags};
use crate::src::objects::js_list_format::JSListFormat_Flags;
use crate::src::objects::js_plural_rules::JSPluralRules_Flags;
use crate::src::objects::js_promise::JSPromise_Flags;
use crate::src::objects::js_regexp::IrRegExpData_Bits;
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormat_Flags;
use crate::src::objects::js_segment_iterator::JSSegmentIterator_Flags;
use crate::src::objects::js_segmenter::JSSegmenter_Flags;
use crate::src::objects::js_segments::JSSegments_Flags;
use crate::src::objects::js_weak_refs::JSFinalizationRegistry_Flags;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject_Flags;
use crate::src::objects::prototype_info::PrototypeInfo_Flags;
use crate::src::objects::script::Script_Flags;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{ModuleRequest_Flags, SourceTextModule_Flags};
use crate::src::objects::tagged::{
    Tagged_0862, Tagged_0e25, Tagged_142c, Tagged_17a2, Tagged_1e08, Tagged_1f9b, Tagged_24bc, Tagged_2564,
    Tagged_2663, Tagged_487e, Tagged_4e56, Tagged_531d, Tagged_5473, Tagged_5b87, Tagged_5e7b, Tagged_69f1,
    Tagged_7ba8, Tagged_803d, Tagged_8a87, Tagged_8d14, Tagged_8d97, Tagged_99ae, Tagged_99d4, Tagged_9f24,
    Tagged_ArrayList, Tagged_Boolean, Tagged_ByteArray, Tagged_BytecodeArray, Tagged_BytecodeWrapper, Tagged_Cell,
    Tagged_ClosureFeedbackCellArray, Tagged_Code, Tagged_CodeWrapper, Tagged_Context, Tagged_CppGCManagedBase,
    Tagged_CppGCManaged_BackingStore, Tagged_CppGCManaged_Duration, Tagged_CppGCManaged_Instant,
    Tagged_CppGCManaged_NativeModule, Tagged_CppGCManaged_PlainDate, Tagged_CppGCManaged_PlainDateTime,
    Tagged_CppGCManaged_PlainMonthDay, Tagged_CppGCManaged_PlainTime, Tagged_CppGCManaged_PlainYearMonth,
    Tagged_CppGCManaged_PluralRulesInternal, Tagged_CppGCManaged_ZonedDateTime, Tagged_DependentCode, Tagged_EnumCache,
    Tagged_FeedbackCell, Tagged_FixedArray, Tagged_FixedArrayBase, Tagged_FixedUInt32Array, Tagged_Foreign,
    Tagged_HeapObject, Tagged_InstructionStream, Tagged_InterceptorInfo, Tagged_InternalizedString, Tagged_JSAny,
    Tagged_JSArray, Tagged_JSArrayBuffer, Tagged_JSCallable, Tagged_JSFinalizationRegistry, Tagged_JSFunction,
    Tagged_JSGeneratorObject, Tagged_JSGlobalProxy, Tagged_JSObject, Tagged_JSObjectOrUndefined, Tagged_JSPromise,
    Tagged_JSPrototype, Tagged_JSReceiver, Tagged_Map, Tagged_MaybeObject, Tagged_Module, Tagged_Name,
    Tagged_NameToIndexHashTable, Tagged_NativeContext, Tagged_Number, Tagged_Object,
    Tagged_ObjectBoilerplateDescription, Tagged_ObjectHashTable, Tagged_PreparseData, Tagged_ProtectedFixedArray,
    Tagged_ProtectedWeakFixedArray, Tagged_ReadOnly_FixedArray, Tagged_ReadOnly_Null, Tagged_ReadOnly_TheHole,
    Tagged_ReadOnly_Undefined, Tagged_ReadOnly_WeakFixedArray, Tagged_RegExpDataWrapper, Tagged_Script,
    Tagged_SharedFunctionInfo, Tagged_Smi, Tagged_StackTraceInfo, Tagged_String_, Tagged_TrustedByteArray,
    Tagged_TrustedFixedAddressArray, Tagged_TrustedFixedArray, Tagged_TrustedManaged_NativeModule,
    Tagged_TrustedObject, Tagged_TrustedPodArray_WireBytesRef, Tagged_TurbofanType, Tagged_Union_ArrayList_Undefined,
    Tagged_Union_ByteArray_FixedArray, Tagged_Union_Cell_Undefined, Tagged_Union_CoverageInfo_Undefined,
    Tagged_Union_DependentCode_Map, Tagged_Union_DescriptorArray_WasmStruct, Tagged_Union_JSArrayBuffer_Undefined,
    Tagged_Union_JSFunction_Smi, Tagged_Union_JSFunction_Undefined, Tagged_Union_JSPromise_Undefined,
    Tagged_Union_JSReceiver_Undefined, Tagged_Union_Name_Undefined, Tagged_Union_Null_Weak_Map,
    Tagged_Union_Object_Hole, Tagged_Union_ScopeInfo_Undefined, Tagged_Union_SharedFunctionInfo_Script,
    Tagged_Union_Smi_AllocationSite, Tagged_Union_Smi_ByteArray, Tagged_Union_Smi_BytecodeArray, Tagged_Union_Smi_Cell,
    Tagged_Union_Smi_Code, Tagged_Union_Smi_CppGCManagedBase, Tagged_Union_Smi_FixedArray,
    Tagged_Union_Smi_FixedArray_Undefined, Tagged_Union_Smi_Foreign_Undefined, Tagged_Union_Smi_Hole,
    Tagged_Union_Smi_JSObject, Tagged_Union_Smi_LoadHandler, Tagged_Union_Smi_PromiseReaction,
    Tagged_Union_Smi_SharedFunctionInfo, Tagged_Union_Smi_String_, Tagged_Union_Smi_String__ScopeInfo,
    Tagged_Union_Smi_TrustedByteArray, Tagged_Union_Smi_TrustedObject, Tagged_Union_Smi_Undefined,
    Tagged_Union_Smi_WeakArrayList, Tagged_Union_SourceTextModule_TheHole, Tagged_Union_StackTraceInfo_TheHole,
    Tagged_Union_String__Undefined, Tagged_Union_TheHole_JSObject, Tagged_Union_Undefined_AccessCheckInfo,
    Tagged_Union_Undefined_InterceptorInfo, Tagged_Union_Undefined_JSFunction, Tagged_Union_WasmCustomMapWrapper_Null,
    Tagged_Union_WeakArrayList_Undefined, Tagged_Union_WeakCell_Undefined, Tagged_WasmCustomMap,
    Tagged_WasmDispatchTable, Tagged_WasmDispatchTableForImports, Tagged_WasmFuncRef, Tagged_WasmInstanceObject,
    Tagged_WasmInternalFunction, Tagged_WasmModuleObject, Tagged_WasmStackObject, Tagged_WasmSuspenderObject,
    Tagged_WasmTrustedInstanceData, Tagged_WeakArrayList, Tagged_a4a9, Tagged_a613, Tagged_ac1b, Tagged_accb,
    Tagged_af7b, Tagged_afe1, Tagged_bf90, Tagged_cc7d, Tagged_d84f, Tagged_e64c, Tagged_efc8, Tagged_faf3,
};
use crate::src::objects::tagged_impl::TaggedImpl_0_u32;
use crate::src::objects::templates::{ObjectTemplateInfo_Flags, TemplateInfo_Flags};
use crate::src::utils::boxed_float::Float64;

impl TaggedMember_ArrayList {
    // static
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_ByteArray {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_BytecodeArray_baf2 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedMember_BytecodeWrapper {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Cell {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_ClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Code_144a {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedMember_Context {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_CppGCManaged_Duration {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_CppGCManaged_Instant {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_CppGCManaged_PlainDate {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_CppGCManaged_PlainDateTime {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_CppGCManaged_PlainMonthDay {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_CppGCManaged_PlainTime {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_CppGCManaged_PlainYearMonth {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_CppGCManaged_ZonedDateTime {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_CppGCManaged_BackingStore {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_c12d {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_e0a6 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_CppGCManaged_PluralRulesInternal {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_CppGCManaged_NativeModule {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_DependentCode {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_EnumCache {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_FeedbackCell {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_FixedArray {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_FixedArrayBase {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Foreign {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_HeapObject {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_InterceptorInfo {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_InternalizedString {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_JSArrayBuffer {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_JSFinalizationRegistry {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_JSFunction {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_JSGeneratorObject {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_JSGlobalProxy {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_JSObject {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_JSPromise {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_JSReceiver {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Module {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Name {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_NameToIndexHashTable {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_NativeContext {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_ObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_ObjectHashTable {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_PreparseData {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_RegExpDataWrapper {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Script {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_SharedFunctionInfo {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Smi {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        V8HeapCompressionScheme::DecompressTaggedSigned(tagged_value)
    }
}

impl TaggedMember_StackTraceInfo {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_String_ {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_TrustedByteArray_f465 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedMember_7b52 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedMember_Union_ArrayList_Undefined {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_28cd {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_ByteArray_FixedArray {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Cell_Undefined {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_CoverageInfo_Undefined {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_DependentCode_Map {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_DescriptorArray_WasmStruct {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_07dd {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_7e2d {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_0049 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_42ea {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_993a {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_JSArrayBuffer_Undefined {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_JSCallable {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_fc43 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_JSFunction_Smi {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_JSFunction_Undefined {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_3610 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_JSObjectOrUndefined {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_810b {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_JSPromise_Undefined {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_55dd {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_JSPrototype {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_JSReceiver_Undefined {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Name_Undefined {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Object_Hole {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_3116 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_92bb {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_ScopeInfo_Undefined {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_9752 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_SharedFunctionInfo_Script {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_3d82 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Smi_AllocationSite {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Smi_ByteArray {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_923b {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedMember_f77a {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Smi_Cell {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Smi_Code {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Smi_CppGCManagedBase {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_c02b {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Smi_FixedArray_Undefined {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Smi_FixedArray {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Smi_Foreign_Undefined {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_8f8e {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_086f {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_JSAny {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_1eb5 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Number {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_MaybeObject {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Smi_Hole {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_4598 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Smi_JSObject {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Smi_LoadHandler {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_3aa6 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_d500 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Smi_PromiseReaction {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Smi_SharedFunctionInfo {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Smi_String__ScopeInfo {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Smi_String_ {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_9463 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_3362 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedMember_0f9b {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedMember_b24f {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedMember_Union_Smi_Undefined {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Smi_WeakArrayList {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_SourceTextModule_TheHole {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_StackTraceInfo_TheHole {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_String__Undefined {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_6f09 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_TheHole_JSObject {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Undefined_AccessCheckInfo {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_a145 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_8eba {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Undefined_InterceptorInfo {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_Undefined_JSFunction {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_43b2 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_bd01 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_WasmCustomMapWrapper_Null {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_2772 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedMember_Union_WeakArrayList_Undefined {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_Union_WeakCell_Undefined {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_0392 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_WasmCustomMap {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_WasmFuncRef {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_c9c0 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedMember_WasmModuleObject {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_2e87 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedMember_39a5 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedMember_WeakArrayList {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedMember_ArrayList {
    // static
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Boolean {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_ByteArray {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_BytecodeArray_baf2 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedMember_BytecodeWrapper {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Cell {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_ClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Code_144a {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Context {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_CppGCManaged_Duration {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_CppGCManaged_Instant {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_CppGCManaged_PlainDate {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_CppGCManaged_PlainDateTime {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_CppGCManaged_PlainMonthDay {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_CppGCManaged_PlainTime {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_CppGCManaged_PlainYearMonth {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_CppGCManaged_ZonedDateTime {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_CppGCManaged_BackingStore {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_c12d {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_e0a6 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_CppGCManaged_PluralRulesInternal {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_CppGCManaged_NativeModule {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_CppGCManagedBase {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_DependentCode {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_EnumCache {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_FeedbackCell {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_FixedArray {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_FixedArrayBase {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Foreign {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_HeapObject {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_InterceptorInfo {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_InternalizedString {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_JSArray {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_JSArrayBuffer {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_JSFunction {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_JSGlobalProxy {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_JSObject {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_JSPromise {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_JSReceiver {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Map {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Module {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Name {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_NameToIndexHashTable {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_NativeContext {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_ObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_ObjectHashTable {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_PreparseData {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_RegExpDataWrapper {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Script {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_SharedFunctionInfo {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Smi {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_StackTraceInfo {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_String_ {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_TrustedByteArray_f465 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedMember_7b52 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedMember_TurbofanType {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_ArrayList_Undefined {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_ByteArray_FixedArray {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Cell_Undefined {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_CoverageInfo_Undefined {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_DependentCode_Map {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_DescriptorArray_WasmStruct {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_07dd {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_7e2d {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_0049 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_42ea {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_993a {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_JSArrayBuffer_Undefined {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_JSCallable {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_fc43 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_JSFunction_Smi {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_JSFunction_Undefined {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_3610 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_JSObjectOrUndefined {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_JSPromise_Undefined {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_55dd {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_JSPrototype {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_JSReceiver_Undefined {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Name_Undefined {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Null_Weak_Map {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Object_Hole {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_3116 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_92bb {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_ScopeInfo_Undefined {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_9752 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_SharedFunctionInfo_Script {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_3d82 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_AllocationSite {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_ByteArray {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_923b {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedMember_f77a {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_Cell {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_Code {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_CppGCManagedBase {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_c02b {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_FixedArray_Undefined {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_FixedArray {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_Foreign_Undefined {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_54d2 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_8f8e {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_0861 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_086f {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_JSAny {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_1eb5 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Number {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_MaybeObject {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_Hole {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_4598 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_JSObject {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_LoadHandler {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_3aa6 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_d500 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_PromiseReaction {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_SharedFunctionInfo {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_String__ScopeInfo {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_String_ {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_9463 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_3362 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedMember_0f9b {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedMember_b24f {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_Undefined {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Smi_WeakArrayList {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_SourceTextModule_TheHole {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_StackTraceInfo_TheHole {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_String__Undefined {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_6f09 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_TheHole_JSObject {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Undefined_AccessCheckInfo {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_a145 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_8eba {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Undefined_InterceptorInfo {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_Undefined_JSFunction {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_43b2 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_bd01 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_WasmCustomMapWrapper_Null {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_2772 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_WeakArrayList_Undefined {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Union_WeakCell_Undefined {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_0392 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_WasmCustomMap {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_WasmFuncRef {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_c9c0 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedMember_WasmModuleObject {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_WasmStackObject {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_2e87 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedMember_39a5 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedMember_WeakArrayList {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: Tagged_Smi) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_Object::new_TaggedImpl_1_usize(value.base));
    }
}

impl TaggedMember_Smi {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: Tagged_Smi) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Smi_CppGCManagedBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: Tagged_Smi) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_Union_Smi_CppGCManagedBase::new_Smi(value));
    }
}

impl TaggedMember_Union_Smi_FixedArray {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: Tagged_Smi) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_Union_Smi_FixedArray::new_Smi(value));
    }
}

impl TaggedMember_MaybeObject {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: Tagged_Smi) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_MaybeObject::new_Smi(value));
    }
}

impl TaggedMember_4598 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: Tagged_Smi) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_a613::new_Smi(value));
    }
}

impl TaggedMember_Union_Smi_String__ScopeInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: Tagged_Smi) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_Union_Smi_String__ScopeInfo::new_Smi(value));
    }
}

impl TaggedMember_Union_Smi_WeakArrayList {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: Tagged_Smi) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_Union_Smi_WeakArrayList::new_Smi(value));
    }
}

impl TaggedMember_FixedArray {
    #[inline]
    pub unsafe fn ctor_FixedArray(this: *mut Self, value: Tagged_ReadOnly_FixedArray) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_FixedArray::new_ReadOnly_FixedArray(value));
    }
}

impl TaggedMember_HeapObject {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, value.base.base);
    }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn ctor_Null(this: *mut Self, value: Tagged_ReadOnly_Null) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_Object::new_TaggedImpl_1_usize(value.base.base.base));
    }

    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_Object::new_TaggedImpl_1_usize(value.base.base.base));
    }
}

impl TaggedMember_Union_ArrayList_Undefined {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_Union_ArrayList_Undefined::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_07dd {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_bf90::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_0049 {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_e64c::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_Union_JSFunction_Undefined {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_Union_JSFunction_Undefined::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_3610 {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_0862::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_3116 {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_faf3::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_92bb {
    #[inline]
    pub unsafe fn ctor_TheHole(this: *mut Self, value: Tagged_ReadOnly_TheHole) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_487e::new_ReadOnly_TheHole(value));
    }
}

impl TaggedMember_Union_ScopeInfo_Undefined {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_Union_ScopeInfo_Undefined::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_Union_Smi_FixedArray_Undefined {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_Union_Smi_FixedArray_Undefined::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_Union_Smi_Foreign_Undefined {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_Union_Smi_Foreign_Undefined::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_54d2 {
    #[inline]
    pub unsafe fn ctor_TheHole(this: *mut Self, value: Tagged_ReadOnly_TheHole) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_2663::new_ReadOnly_TheHole(value));
    }
}

impl TaggedMember_0861 {
    #[inline]
    pub unsafe fn ctor_TheHole(this: *mut Self, value: Tagged_ReadOnly_TheHole) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_1e08::new_ReadOnly_TheHole(value));
    }
}

impl TaggedMember_MaybeObject {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_MaybeObject::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_Union_String__Undefined {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_Union_String__Undefined::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_Union_Undefined_AccessCheckInfo {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_Union_Undefined_AccessCheckInfo::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_a145 {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_69f1::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_8eba {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_cc7d::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_Union_Undefined_InterceptorInfo {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_Union_Undefined_InterceptorInfo::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_bd01 {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_afe1::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_Union_WeakArrayList_Undefined {
    #[inline]
    pub unsafe fn ctor_Undefined(this: *mut Self, value: Tagged_ReadOnly_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_Union_WeakArrayList_Undefined::new_ReadOnly_Undefined(value));
    }
}

impl TaggedMember_0392 {
    #[inline]
    pub unsafe fn ctor_WeakFixedArray(this: *mut Self, value: Tagged_ReadOnly_WeakFixedArray) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store_no_write_barrier(this, Tagged_efc8::new_ReadOnly_WeakFixedArray(value));
    }
}

impl TaggedMember_ByteArray {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_ByteArray) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_ClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_ClosureFeedbackCellArray) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_Context {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_Context) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_FeedbackCell {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_FeedbackCell) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_FixedArray {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_FixedArray) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_FixedArrayBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_FixedArrayBase) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_Foreign {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_Foreign) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_JSPromise {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_JSPromise) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_JSReceiver {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_JSReceiver) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_Map {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_Map) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_NativeContext {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_NativeContext) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn ctor_AllocationWitness_ref_Tagged_Object(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: Tagged_Object,
    ) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_ObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_ObjectBoilerplateDescription) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_SharedFunctionInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_SharedFunctionInfo) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_StackTraceInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_StackTraceInfo) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_String_ {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_String_) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_0049 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_e64c) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_Union_JSFunction_Smi {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_Union_JSFunction_Smi) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_Union_JSReceiver_Undefined {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_Union_JSReceiver_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_Union_ScopeInfo_Undefined {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_Union_ScopeInfo_Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_Union_SharedFunctionInfo_Script {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: Tagged_Union_SharedFunctionInfo_Script,
    ) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_c02b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_4e56) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_JSAny {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_JSAny) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_Union_String__Undefined {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_Union_String__Undefined) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_a145 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_69f1) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_2772 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, value: Tagged_8a87) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::store(this, AllocationWitness::object(witness), value, AllocationWitness::write_barrier_mode(witness));
    }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn ctor_AllocationWitness_ref_Tagged_Object_RelaxedStor(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: Tagged_Object,
        p3: RelaxedStoreTag,
    ) {
        *(this as *mut TaggedImpl_0_u32) = TaggedImpl_0_u32::new();
        Self::Relaxed_Store(
            this,
            AllocationWitness::object(witness),
            value,
            AllocationWitness::write_barrier_mode(witness),
        );
    }
}

impl TaggedMember_ArrayList {
    #[inline]
    pub unsafe fn load(self) -> Tagged_ArrayList { Tagged_ArrayList::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_ByteArray {
    #[inline]
    pub unsafe fn load(self) -> Tagged_ByteArray { Tagged_ByteArray::new_usize(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_BytecodeArray_baf2 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_BytecodeArray {
        Tagged_BytecodeArray::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_BytecodeWrapper {
    #[inline]
    pub unsafe fn load(self) -> Tagged_BytecodeWrapper {
        Tagged_BytecodeWrapper::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Cell {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Cell { Tagged_Cell::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_ClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn load(self) -> Tagged_ClosureFeedbackCellArray {
        Tagged_ClosureFeedbackCellArray::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Code_144a {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Code { Tagged_Code::new_usize(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Context {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Context { Tagged_Context::new_usize(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_CppGCManaged_Duration {
    #[inline]
    pub unsafe fn load(self) -> Tagged_CppGCManaged_Duration {
        Tagged_CppGCManaged_Duration::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_CppGCManaged_Instant {
    #[inline]
    pub unsafe fn load(self) -> Tagged_CppGCManaged_Instant {
        Tagged_CppGCManaged_Instant::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_CppGCManaged_PlainDate {
    #[inline]
    pub unsafe fn load(self) -> Tagged_CppGCManaged_PlainDate {
        Tagged_CppGCManaged_PlainDate::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_CppGCManaged_PlainDateTime {
    #[inline]
    pub unsafe fn load(self) -> Tagged_CppGCManaged_PlainDateTime {
        Tagged_CppGCManaged_PlainDateTime::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_CppGCManaged_PlainMonthDay {
    #[inline]
    pub unsafe fn load(self) -> Tagged_CppGCManaged_PlainMonthDay {
        Tagged_CppGCManaged_PlainMonthDay::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_CppGCManaged_PlainTime {
    #[inline]
    pub unsafe fn load(self) -> Tagged_CppGCManaged_PlainTime {
        Tagged_CppGCManaged_PlainTime::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_CppGCManaged_PlainYearMonth {
    #[inline]
    pub unsafe fn load(self) -> Tagged_CppGCManaged_PlainYearMonth {
        Tagged_CppGCManaged_PlainYearMonth::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_CppGCManaged_ZonedDateTime {
    #[inline]
    pub unsafe fn load(self) -> Tagged_CppGCManaged_ZonedDateTime {
        Tagged_CppGCManaged_ZonedDateTime::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_CppGCManaged_BackingStore {
    #[inline]
    pub unsafe fn load(self) -> Tagged_CppGCManaged_BackingStore {
        Tagged_CppGCManaged_BackingStore::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_c12d {
    #[inline]
    pub unsafe fn load(self) -> Tagged_d84f { Tagged_d84f::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_e0a6 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_99ae { Tagged_99ae::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_CppGCManaged_PluralRulesInternal {
    #[inline]
    pub unsafe fn load(self) -> Tagged_CppGCManaged_PluralRulesInternal {
        Tagged_CppGCManaged_PluralRulesInternal::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_CppGCManaged_NativeModule {
    #[inline]
    pub unsafe fn load(self) -> Tagged_CppGCManaged_NativeModule {
        Tagged_CppGCManaged_NativeModule::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_DependentCode {
    #[inline]
    pub unsafe fn load(self) -> Tagged_DependentCode {
        Tagged_DependentCode::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_EnumCache {
    #[inline]
    pub unsafe fn load(self) -> Tagged_EnumCache { Tagged_EnumCache::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_FeedbackCell {
    #[inline]
    pub unsafe fn load(self) -> Tagged_FeedbackCell { Tagged_FeedbackCell::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_FixedArray {
    #[inline]
    pub unsafe fn load(self) -> Tagged_FixedArray {
        Tagged_FixedArray::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_FixedArrayBase {
    #[inline]
    pub unsafe fn load(self) -> Tagged_FixedArrayBase {
        Tagged_FixedArrayBase::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Foreign {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Foreign { Tagged_Foreign::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_HeapObject {
    #[inline]
    pub unsafe fn load(self) -> Tagged_HeapObject {
        Tagged_HeapObject::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_InterceptorInfo {
    #[inline]
    pub unsafe fn load(self) -> Tagged_InterceptorInfo {
        Tagged_InterceptorInfo::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_InternalizedString {
    #[inline]
    pub unsafe fn load(self) -> Tagged_InternalizedString {
        Tagged_InternalizedString::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_JSArrayBuffer {
    #[inline]
    pub unsafe fn load(self) -> Tagged_JSArrayBuffer {
        Tagged_JSArrayBuffer::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_JSFinalizationRegistry {
    #[inline]
    pub unsafe fn load(self) -> Tagged_JSFinalizationRegistry {
        Tagged_JSFinalizationRegistry::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_JSFunction {
    #[inline]
    pub unsafe fn load(self) -> Tagged_JSFunction {
        Tagged_JSFunction::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_JSGeneratorObject {
    #[inline]
    pub unsafe fn load(self) -> Tagged_JSGeneratorObject {
        Tagged_JSGeneratorObject::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_JSGlobalProxy {
    #[inline]
    pub unsafe fn load(self) -> Tagged_JSGlobalProxy {
        Tagged_JSGlobalProxy::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_JSObject {
    #[inline]
    pub unsafe fn load(self) -> Tagged_JSObject { Tagged_JSObject::new_usize(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_JSPromise {
    #[inline]
    pub unsafe fn load(self) -> Tagged_JSPromise { Tagged_JSPromise::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_JSReceiver {
    #[inline]
    pub unsafe fn load(self) -> Tagged_JSReceiver {
        Tagged_JSReceiver::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Module {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Module { Tagged_Module::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Name {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Name { Tagged_Name::new_usize(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_NameToIndexHashTable {
    #[inline]
    pub unsafe fn load(self) -> Tagged_NameToIndexHashTable {
        Tagged_NameToIndexHashTable::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_NativeContext {
    #[inline]
    pub unsafe fn load(self) -> Tagged_NativeContext {
        Tagged_NativeContext::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Object { Tagged_Object::new_usize(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_ObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn load(self) -> Tagged_ObjectBoilerplateDescription {
        Tagged_ObjectBoilerplateDescription::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_ObjectHashTable {
    #[inline]
    pub unsafe fn load(self) -> Tagged_ObjectHashTable {
        Tagged_ObjectHashTable::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_PreparseData {
    #[inline]
    pub unsafe fn load(self) -> Tagged_PreparseData {
        Tagged_PreparseData::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_RegExpDataWrapper {
    #[inline]
    pub unsafe fn load(self) -> Tagged_RegExpDataWrapper {
        Tagged_RegExpDataWrapper::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Script {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Script { Tagged_Script::new_usize(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_SharedFunctionInfo {
    #[inline]
    pub unsafe fn load(self) -> Tagged_SharedFunctionInfo {
        Tagged_SharedFunctionInfo::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Smi {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Smi { Tagged_Smi::new_usize(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_StackTraceInfo {
    #[inline]
    pub unsafe fn load(self) -> Tagged_StackTraceInfo {
        Tagged_StackTraceInfo::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_String_ {
    #[inline]
    pub unsafe fn load(self) -> Tagged_String_ { Tagged_String_::new_usize(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_TrustedByteArray_f465 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_TrustedByteArray {
        Tagged_TrustedByteArray::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_7b52 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_TrustedFixedArray {
        Tagged_TrustedFixedArray::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_ArrayList_Undefined {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_ArrayList_Undefined {
        Tagged_Union_ArrayList_Undefined::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_28cd {
    #[inline]
    pub unsafe fn load(self) -> Tagged_531d { Tagged_531d::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Union_ByteArray_FixedArray {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_ByteArray_FixedArray {
        Tagged_Union_ByteArray_FixedArray::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_Cell_Undefined {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Cell_Undefined {
        Tagged_Union_Cell_Undefined::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_CoverageInfo_Undefined {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_CoverageInfo_Undefined {
        Tagged_Union_CoverageInfo_Undefined::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_DependentCode_Map {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_DependentCode_Map {
        Tagged_Union_DependentCode_Map::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_DescriptorArray_WasmStruct {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_DescriptorArray_WasmStruct {
        Tagged_Union_DescriptorArray_WasmStruct::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_07dd {
    #[inline]
    pub unsafe fn load(self) -> Tagged_bf90 { Tagged_bf90::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_7e2d {
    #[inline]
    pub unsafe fn load(self) -> Tagged_803d { Tagged_803d::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_0049 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_e64c { Tagged_e64c::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_42ea {
    #[inline]
    pub unsafe fn load(self) -> Tagged_24bc { Tagged_24bc::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Union_JSArrayBuffer_Undefined {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_JSArrayBuffer_Undefined {
        Tagged_Union_JSArrayBuffer_Undefined::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_JSCallable {
    #[inline]
    pub unsafe fn load(self) -> Tagged_JSCallable { Tagged_JSCallable::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_fc43 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_142c { Tagged_142c::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Union_JSFunction_Smi {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_JSFunction_Smi {
        Tagged_Union_JSFunction_Smi::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_JSFunction_Undefined {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_JSFunction_Undefined {
        Tagged_Union_JSFunction_Undefined::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_3610 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_0862 { Tagged_0862::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_JSObjectOrUndefined {
    #[inline]
    pub unsafe fn load(self) -> Tagged_JSObjectOrUndefined {
        Tagged_JSObjectOrUndefined::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_810b {
    #[inline]
    pub unsafe fn load(self) -> Tagged_2564 { Tagged_2564::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Union_JSPromise_Undefined {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_JSPromise_Undefined {
        Tagged_Union_JSPromise_Undefined::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_JSPrototype {
    #[inline]
    pub unsafe fn load(self) -> Tagged_JSPrototype {
        Tagged_JSPrototype::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_JSReceiver_Undefined {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_JSReceiver_Undefined {
        Tagged_Union_JSReceiver_Undefined::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_Object_Hole {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Object_Hole {
        Tagged_Union_Object_Hole::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_3116 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_faf3 { Tagged_faf3::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_92bb {
    #[inline]
    pub unsafe fn load(self) -> Tagged_487e { Tagged_487e::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Union_ScopeInfo_Undefined {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_ScopeInfo_Undefined {
        Tagged_Union_ScopeInfo_Undefined::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_9752 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_0e25 { Tagged_0e25::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Union_SharedFunctionInfo_Script {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_SharedFunctionInfo_Script {
        Tagged_Union_SharedFunctionInfo_Script::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_3d82 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_99d4 { Tagged_99d4::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Union_Smi_AllocationSite {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Smi_AllocationSite {
        Tagged_Union_Smi_AllocationSite::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_Smi_ByteArray {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Smi_ByteArray {
        Tagged_Union_Smi_ByteArray::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_923b {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Smi_BytecodeArray {
        Tagged_Union_Smi_BytecodeArray::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_f77a {
    #[inline]
    pub unsafe fn load(self) -> Tagged_ac1b { Tagged_ac1b::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Union_Smi_Cell {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Smi_Cell {
        Tagged_Union_Smi_Cell::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_Smi_Code {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Smi_Code {
        Tagged_Union_Smi_Code::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_Smi_CppGCManagedBase {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Smi_CppGCManagedBase {
        Tagged_Union_Smi_CppGCManagedBase::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_c02b {
    #[inline]
    pub unsafe fn load(self) -> Tagged_4e56 { Tagged_4e56::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Union_Smi_FixedArray_Undefined {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Smi_FixedArray_Undefined {
        Tagged_Union_Smi_FixedArray_Undefined::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_Smi_FixedArray {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Smi_FixedArray {
        Tagged_Union_Smi_FixedArray::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_Smi_Foreign_Undefined {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Smi_Foreign_Undefined {
        Tagged_Union_Smi_Foreign_Undefined::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_8f8e {
    #[inline]
    pub unsafe fn load(self) -> Tagged_accb { Tagged_accb::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_JSAny {
    #[inline]
    pub unsafe fn load(self) -> Tagged_JSAny { Tagged_JSAny::new_usize(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_1eb5 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_8d97 { Tagged_8d97::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Number {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Number { Tagged_Number::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_MaybeObject {
    #[inline]
    pub unsafe fn load(self) -> Tagged_MaybeObject {
        Tagged_MaybeObject::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_4598 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_a613 { Tagged_a613::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Union_Smi_JSObject {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Smi_JSObject {
        Tagged_Union_Smi_JSObject::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_Smi_LoadHandler {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Smi_LoadHandler {
        Tagged_Union_Smi_LoadHandler::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_3aa6 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_9f24 { Tagged_9f24::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_d500 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_5473 { Tagged_5473::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Union_Smi_PromiseReaction {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Smi_PromiseReaction {
        Tagged_Union_Smi_PromiseReaction::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_Smi_SharedFunctionInfo {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Smi_SharedFunctionInfo {
        Tagged_Union_Smi_SharedFunctionInfo::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_Smi_String_ {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Smi_String_ {
        Tagged_Union_Smi_String_::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_9463 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_1f9b { Tagged_1f9b::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Union_Smi_WeakArrayList {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Smi_WeakArrayList {
        Tagged_Union_Smi_WeakArrayList::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_SourceTextModule_TheHole {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_SourceTextModule_TheHole {
        Tagged_Union_SourceTextModule_TheHole::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_StackTraceInfo_TheHole {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_StackTraceInfo_TheHole {
        Tagged_Union_StackTraceInfo_TheHole::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_String__Undefined {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_String__Undefined {
        Tagged_Union_String__Undefined::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_6f09 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_af7b { Tagged_af7b::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Union_Undefined_AccessCheckInfo {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Undefined_AccessCheckInfo {
        Tagged_Union_Undefined_AccessCheckInfo::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_a145 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_69f1 { Tagged_69f1::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_8eba {
    #[inline]
    pub unsafe fn load(self) -> Tagged_cc7d { Tagged_cc7d::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Union_Undefined_InterceptorInfo {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Undefined_InterceptorInfo {
        Tagged_Union_Undefined_InterceptorInfo::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_Undefined_JSFunction {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_Undefined_JSFunction {
        Tagged_Union_Undefined_JSFunction::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_43b2 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_a4a9 { Tagged_a4a9::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_bd01 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_afe1 { Tagged_afe1::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Union_WasmCustomMapWrapper_Null {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_WasmCustomMapWrapper_Null {
        Tagged_Union_WasmCustomMapWrapper_Null::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_2772 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_8a87 { Tagged_8a87::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_Union_WeakArrayList_Undefined {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_WeakArrayList_Undefined {
        Tagged_Union_WeakArrayList_Undefined::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_Union_WeakCell_Undefined {
    #[inline]
    pub unsafe fn load(self) -> Tagged_Union_WeakCell_Undefined {
        Tagged_Union_WeakCell_Undefined::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_0392 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_efc8 { Tagged_efc8::new(Self::tagged_to_full(self.base.ptr())) }
}

impl TaggedMember_WasmCustomMap {
    #[inline]
    pub unsafe fn load(self) -> Tagged_WasmCustomMap {
        Tagged_WasmCustomMap::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_WasmFuncRef {
    #[inline]
    pub unsafe fn load(self) -> Tagged_WasmFuncRef {
        Tagged_WasmFuncRef::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_c9c0 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_WasmInternalFunction {
        Tagged_WasmInternalFunction::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_WasmModuleObject {
    #[inline]
    pub unsafe fn load(self) -> Tagged_WasmModuleObject {
        Tagged_WasmModuleObject::new(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_2e87 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_WasmSuspenderObject {
        Tagged_WasmSuspenderObject::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_39a5 {
    #[inline]
    pub unsafe fn load(self) -> Tagged_WasmTrustedInstanceData {
        Tagged_WasmTrustedInstanceData::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_WeakArrayList {
    #[inline]
    pub unsafe fn load(self) -> Tagged_WeakArrayList {
        Tagged_WeakArrayList::new_usize(Self::tagged_to_full(self.base.ptr()))
    }
}

impl TaggedMember_ArrayList {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_ArrayList, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Boolean {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_Boolean, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_ByteArray {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_ByteArray, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_BytecodeArray_baf2 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_BytecodeArray, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_BytecodeWrapper {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_BytecodeWrapper, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Cell {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_Cell, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_ClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_ClosureFeedbackCellArray,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Code_144a {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_Code, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Context {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_Context, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_CppGCManaged_Duration {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_Duration,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_CppGCManaged_Instant {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_Instant,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_CppGCManaged_PlainDate {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_PlainDate,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_CppGCManaged_PlainDateTime {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_PlainDateTime,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_CppGCManaged_PlainMonthDay {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_PlainMonthDay,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_CppGCManaged_PlainTime {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_PlainTime,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_CppGCManaged_PlainYearMonth {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_PlainYearMonth,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_CppGCManaged_ZonedDateTime {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_ZonedDateTime,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_CppGCManaged_BackingStore {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_BackingStore,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_c12d {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_d84f, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_e0a6 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_99ae, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_CppGCManaged_PluralRulesInternal {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_PluralRulesInternal,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_CppGCManaged_NativeModule {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_NativeModule,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_CppGCManagedBase {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManagedBase,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_DependentCode {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_DependentCode, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_EnumCache {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_EnumCache, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_FeedbackCell {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_FeedbackCell, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_FixedArray {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_FixedArrayBase {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_FixedArrayBase, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Foreign {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_Foreign, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_HeapObject {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_HeapObject, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_InterceptorInfo {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_InterceptorInfo, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_InternalizedString {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_InternalizedString,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_JSArray {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_JSArray, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_JSArrayBuffer {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_JSArrayBuffer, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_JSFunction {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_JSFunction, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_JSGlobalProxy {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_JSGlobalProxy, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_JSObject {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_JSObject, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_JSPromise {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_JSPromise, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_JSReceiver {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_JSReceiver, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Map {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_Map, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Module {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_Module, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Name {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_Name, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_NameToIndexHashTable {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_NameToIndexHashTable,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_NativeContext {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_NativeContext, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_ObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_ObjectBoilerplateDescription,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_ObjectHashTable {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_ObjectHashTable, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_PreparseData {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_PreparseData, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_RegExpDataWrapper {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_RegExpDataWrapper,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Script {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_Script, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_SharedFunctionInfo {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_SharedFunctionInfo,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Smi {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_Smi, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
    }
}

impl TaggedMember_StackTraceInfo {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_StackTraceInfo, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_String_ {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_String_, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_TrustedByteArray_f465 {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_TrustedByteArray,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_7b52 {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_TrustedFixedArray,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_TurbofanType {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_TurbofanType, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_ArrayList_Undefined {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_ArrayList_Undefined,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_ByteArray_FixedArray {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_ByteArray_FixedArray,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Cell_Undefined {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Cell_Undefined,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_CoverageInfo_Undefined {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_CoverageInfo_Undefined,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_DependentCode_Map {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_DependentCode_Map,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_DescriptorArray_WasmStruct {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_DescriptorArray_WasmStruct,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_07dd {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_bf90, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_7e2d {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_803d, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_0049 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_e64c, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_42ea {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_24bc, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_JSArrayBuffer_Undefined {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_JSArrayBuffer_Undefined,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_JSCallable {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_JSCallable, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_fc43 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_142c, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_JSFunction_Smi {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_JSFunction_Smi,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_JSFunction_Undefined {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_JSFunction_Undefined,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_3610 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_0862, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_JSObjectOrUndefined {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_JSObjectOrUndefined,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_JSPromise_Undefined {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_JSPromise_Undefined,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_JSPrototype {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_JSPrototype, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_JSReceiver_Undefined {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_JSReceiver_Undefined,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Null_Weak_Map {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Null_Weak_Map,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Object_Hole {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Object_Hole,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_3116 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_faf3, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_92bb {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_487e, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_ScopeInfo_Undefined {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_ScopeInfo_Undefined,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_9752 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_0e25, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_SharedFunctionInfo_Script {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_SharedFunctionInfo_Script,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_3d82 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_99d4, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_AllocationSite {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_AllocationSite,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_923b {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_BytecodeArray,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_f77a {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_ac1b, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_Cell {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_Union_Smi_Cell, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_Code {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_Union_Smi_Code, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_CppGCManagedBase {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_CppGCManagedBase,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_c02b {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_4e56, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_FixedArray_Undefined {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_FixedArray_Undefined,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_FixedArray {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_FixedArray,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_Foreign_Undefined {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_Foreign_Undefined,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_54d2 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_2663, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_8f8e {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_accb, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_0861 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_1e08, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_JSAny {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_JSAny, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_1eb5 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_8d97, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Number {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_Number, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_MaybeObject {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_MaybeObject, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_Hole {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_Union_Smi_Hole, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_4598 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_a613, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_JSObject {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_JSObject,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_LoadHandler {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_LoadHandler,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_3aa6 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_9f24, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_d500 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_5473, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_PromiseReaction {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_PromiseReaction,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_SharedFunctionInfo {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_SharedFunctionInfo,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_String__ScopeInfo {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_String__ScopeInfo,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_String_ {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_String_,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_9463 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_1f9b, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_WeakArrayList {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_WeakArrayList,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_SourceTextModule_TheHole {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_SourceTextModule_TheHole,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_StackTraceInfo_TheHole {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_StackTraceInfo_TheHole,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_String__Undefined {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_String__Undefined,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_6f09 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_af7b, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Undefined_AccessCheckInfo {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Undefined_AccessCheckInfo,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_a145 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_69f1, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_8eba {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_cc7d, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Undefined_InterceptorInfo {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Undefined_InterceptorInfo,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Undefined_JSFunction {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Undefined_JSFunction,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_43b2 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_a4a9, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_bd01 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_afe1, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_WasmCustomMapWrapper_Null {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_WasmCustomMapWrapper_Null,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_2772 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_8a87, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_WeakCell_Undefined {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_WeakCell_Undefined,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_0392 {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_efc8, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_WasmCustomMap {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_WasmCustomMap, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_WasmFuncRef {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_WasmFuncRef, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_c9c0 {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmInternalFunction,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_WasmModuleObject {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmModuleObject,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_WasmStackObject {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_WasmStackObject, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_2e87 {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmSuspenderObject,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_39a5 {
    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmTrustedInstanceData,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_WeakArrayList {
    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged_WeakArrayList, mode: WriteBarrierMode) {
        Self::store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Context {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_Context {
        Tagged_Context::new_usize(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_FeedbackCell {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_FeedbackCell {
        Tagged_FeedbackCell::new(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_FixedArrayBase {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_FixedArrayBase {
        Tagged_FixedArrayBase::new_usize(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_usize(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_PreparseData {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_PreparseData {
        Tagged_PreparseData::new_usize(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_SharedFunctionInfo {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_SharedFunctionInfo {
        Tagged_SharedFunctionInfo::new_usize(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_Smi {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_Smi {
        Tagged_Smi::new_usize(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_String_ {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_String_ {
        Tagged_String_::new_usize(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_Union_Name_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_Union_Name_Undefined {
        Tagged_Union_Name_Undefined::new(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_Union_Smi_Cell {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_Union_Smi_Cell {
        Tagged_Union_Smi_Cell::new(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_c02b {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_4e56 {
        Tagged_4e56::new(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_086f {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_5b87 {
        Tagged_5b87::new(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_JSAny {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_JSAny {
        Tagged_JSAny::new_usize(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_Number {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_Number {
        Tagged_Number::new(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_MaybeObject {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_MaybeObject {
        Tagged_MaybeObject::new_usize(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_Union_Smi_Hole {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_Union_Smi_Hole {
        Tagged_Union_Smi_Hole::new(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_9463 {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_1f9b {
        Tagged_1f9b::new(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_0f9b {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_8d14 {
        Tagged_8d14::new(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_b24f {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_Union_Smi_TrustedObject {
        Tagged_Union_Smi_TrustedObject::new(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_Union_Smi_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_Union_Smi_Undefined {
        Tagged_Union_Smi_Undefined::new(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_6f09 {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Tagged_af7b {
        Tagged_af7b::new(Self::tagged_to_full(AsAtomic32::Relaxed_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_FeedbackCell {
    #[inline]
    pub unsafe fn Relaxed_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_FeedbackCell,
        mode: WriteBarrierMode,
    ) {
        Self::Relaxed_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_FixedArrayBase {
    #[inline]
    pub unsafe fn Relaxed_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_FixedArrayBase,
        mode: WriteBarrierMode,
    ) {
        Self::Relaxed_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn Relaxed_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::Relaxed_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_PreparseData {
    #[inline]
    pub unsafe fn Relaxed_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_PreparseData,
        mode: WriteBarrierMode,
    ) {
        Self::Relaxed_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Smi {
    #[inline]
    pub unsafe fn Relaxed_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_Smi, mode: WriteBarrierMode) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Name_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Name_Undefined,
        mode: WriteBarrierMode,
    ) {
        Self::Relaxed_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_Cell {
    #[inline]
    pub unsafe fn Relaxed_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_Cell,
        mode: WriteBarrierMode,
    ) {
        Self::Relaxed_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_c02b {
    #[inline]
    pub unsafe fn Relaxed_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_4e56, mode: WriteBarrierMode) {
        Self::Relaxed_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_086f {
    #[inline]
    pub unsafe fn Relaxed_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_5b87, mode: WriteBarrierMode) {
        Self::Relaxed_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_JSAny {
    #[inline]
    pub unsafe fn Relaxed_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_JSAny, mode: WriteBarrierMode) {
        Self::Relaxed_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Number {
    #[inline]
    pub unsafe fn Relaxed_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_Number, mode: WriteBarrierMode) {
        Self::Relaxed_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_MaybeObject {
    #[inline]
    pub unsafe fn Relaxed_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_MaybeObject,
        mode: WriteBarrierMode,
    ) {
        Self::Relaxed_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_9463 {
    #[inline]
    pub unsafe fn Relaxed_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_1f9b, mode: WriteBarrierMode) {
        Self::Relaxed_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_0f9b {
    #[inline]
    pub unsafe fn Relaxed_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_8d14, mode: WriteBarrierMode) {
        Self::Relaxed_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_b24f {
    #[inline]
    pub unsafe fn Relaxed_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_TrustedObject,
        mode: WriteBarrierMode,
    ) {
        Self::Relaxed_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_Undefined,
        mode: WriteBarrierMode,
    ) {
        Self::Relaxed_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Context {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_Context {
        Tagged_Context::new_usize(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_FeedbackCell {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_FeedbackCell {
        Tagged_FeedbackCell::new(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_HeapObject {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_HeapObject {
        Tagged_HeapObject::new_usize(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_usize(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_SharedFunctionInfo {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_SharedFunctionInfo {
        Tagged_SharedFunctionInfo::new_usize(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_Smi {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_Smi {
        Tagged_Smi::new_usize(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_Union_DescriptorArray_WasmStruct {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_Union_DescriptorArray_WasmStruct {
        Tagged_Union_DescriptorArray_WasmStruct::new(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_993a {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_17a2 {
        Tagged_17a2::new(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_55dd {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_5e7b {
        Tagged_5e7b::new(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_92bb {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_487e {
        Tagged_487e::new(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_Union_Smi_ByteArray {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_Union_Smi_ByteArray {
        Tagged_Union_Smi_ByteArray::new(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_923b {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_Union_Smi_BytecodeArray {
        Tagged_Union_Smi_BytecodeArray::new(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_MaybeObject {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_MaybeObject {
        Tagged_MaybeObject::new_usize(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_Union_Smi_JSObject {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_Union_Smi_JSObject {
        Tagged_Union_Smi_JSObject::new(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_3aa6 {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_9f24 {
        Tagged_9f24::new(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_Union_Smi_String__ScopeInfo {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_Union_Smi_String__ScopeInfo {
        Tagged_Union_Smi_String__ScopeInfo::new(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_9463 {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_1f9b {
        Tagged_1f9b::new(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_3362 {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_Union_Smi_TrustedByteArray {
        Tagged_Union_Smi_TrustedByteArray::new(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_Union_TheHole_JSObject {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_Union_TheHole_JSObject {
        Tagged_Union_TheHole_JSObject::new(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_a145 {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_69f1 {
        Tagged_69f1::new(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_Union_WeakArrayList_Undefined {
    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> Tagged_Union_WeakArrayList_Undefined {
        Tagged_Union_WeakArrayList_Undefined::new(Self::tagged_to_full(AsAtomic32::Acquire_Load_const_u32(
            TaggedImpl_0_u32::ptr_location_const(this as *const TaggedImpl_0_u32),
        )))
    }
}

impl TaggedMember_Context {
    #[inline]
    pub unsafe fn Release_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_Context, mode: WriteBarrierMode) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_FeedbackCell {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_FeedbackCell,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_HeapObject {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_HeapObject,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn Release_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_SharedFunctionInfo {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_SharedFunctionInfo,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Smi {
    #[inline]
    pub unsafe fn Release_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_Smi, mode: WriteBarrierMode) {
        Self::Release_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_DescriptorArray_WasmStruct {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_DescriptorArray_WasmStruct,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_993a {
    #[inline]
    pub unsafe fn Release_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_17a2, mode: WriteBarrierMode) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_55dd {
    #[inline]
    pub unsafe fn Release_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_5e7b, mode: WriteBarrierMode) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_92bb {
    #[inline]
    pub unsafe fn Release_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_487e, mode: WriteBarrierMode) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_ByteArray {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_ByteArray,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_923b {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_BytecodeArray,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_MaybeObject {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_MaybeObject,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_JSObject {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_JSObject,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_3aa6 {
    #[inline]
    pub unsafe fn Release_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_9f24, mode: WriteBarrierMode) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_Smi_String__ScopeInfo {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_String__ScopeInfo,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_9463 {
    #[inline]
    pub unsafe fn Release_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_1f9b, mode: WriteBarrierMode) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_3362 {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_TrustedByteArray,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_TheHole_JSObject {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_TheHole_JSObject,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_a145 {
    #[inline]
    pub unsafe fn Release_Store(this: *mut Self, host: *mut HeapObject, value: Tagged_69f1, mode: WriteBarrierMode) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_Union_WeakArrayList_Undefined {
    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_WeakArrayList_Undefined,
        mode: WriteBarrierMode,
    ) {
        Self::Release_Store_no_write_barrier(this, value);
        Self::WriteBarrier(this, host, value, mode);
    }
}

impl TaggedMember_ArrayList {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_ArrayList) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Boolean {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Boolean) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_ByteArray {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_ByteArray) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_BytecodeArray_baf2 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_BytecodeArray) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_BytecodeWrapper {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_BytecodeWrapper) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Cell {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Cell) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_ClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_ClosureFeedbackCellArray) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Code_144a {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Code) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Context {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Context) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_CppGCManaged_Duration {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_Duration) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_CppGCManaged_Instant {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_Instant) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_CppGCManaged_PlainDate {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_PlainDate) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_CppGCManaged_PlainDateTime {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_PlainDateTime) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_CppGCManaged_PlainMonthDay {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_PlainMonthDay) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_CppGCManaged_PlainTime {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_PlainTime) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_CppGCManaged_PlainYearMonth {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_PlainYearMonth) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_CppGCManaged_ZonedDateTime {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_ZonedDateTime) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_CppGCManaged_BackingStore {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_BackingStore) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_c12d {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_d84f) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_e0a6 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_99ae) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_CppGCManaged_PluralRulesInternal {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_PluralRulesInternal) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_CppGCManaged_NativeModule {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_NativeModule) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_CppGCManagedBase {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManagedBase) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_DependentCode {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_DependentCode) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_EnumCache {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_EnumCache) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_FeedbackCell {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_FeedbackCell) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_FixedArray {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_FixedArray) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_FixedArrayBase {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_FixedArrayBase) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Foreign {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Foreign) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_HeapObject {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_HeapObject) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_InterceptorInfo {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_InterceptorInfo) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_InternalizedString {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_InternalizedString) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_JSArray {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_JSArray) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_JSArrayBuffer {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_JSArrayBuffer) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_JSFunction {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_JSFunction) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_JSGlobalProxy {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_JSGlobalProxy) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_JSObject {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_JSObject) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_JSPromise {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_JSPromise) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_JSReceiver {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_JSReceiver) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Map {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Map) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Module {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Module) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Name {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Name) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_NameToIndexHashTable {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_NameToIndexHashTable) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_NativeContext {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_NativeContext) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Object) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_ObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_ObjectBoilerplateDescription) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_ObjectHashTable {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_ObjectHashTable) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_PreparseData {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_PreparseData) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_RegExpDataWrapper {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_RegExpDataWrapper) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Script {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Script) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_SharedFunctionInfo {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_SharedFunctionInfo) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Smi {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Smi) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_StackTraceInfo {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_StackTraceInfo) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_String_ {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_String_) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_TrustedByteArray_f465 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_TrustedByteArray) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_7b52 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_TrustedFixedArray) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_TurbofanType {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_TurbofanType) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_ArrayList_Undefined {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_ArrayList_Undefined) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_ByteArray_FixedArray {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_ByteArray_FixedArray) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Cell_Undefined {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Cell_Undefined) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_CoverageInfo_Undefined {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_CoverageInfo_Undefined) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_DependentCode_Map {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_DependentCode_Map) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_DescriptorArray_WasmStruct {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_DescriptorArray_WasmStruct) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_07dd {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_bf90) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_7e2d {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_803d) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_0049 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_e64c) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_42ea {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_24bc) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_JSArrayBuffer_Undefined {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_JSArrayBuffer_Undefined) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_JSCallable {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_JSCallable) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_fc43 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_142c) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_JSFunction_Smi {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_JSFunction_Smi) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_JSFunction_Undefined {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_JSFunction_Undefined) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_3610 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_0862) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_JSObjectOrUndefined {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_JSObjectOrUndefined) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_JSPromise_Undefined {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_JSPromise_Undefined) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_JSPrototype {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_JSPrototype) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_JSReceiver_Undefined {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_JSReceiver_Undefined) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Null_Weak_Map {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Null_Weak_Map) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Object_Hole {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Object_Hole) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_3116 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_faf3) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_92bb {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_487e) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_ScopeInfo_Undefined {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_ScopeInfo_Undefined) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_9752 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_0e25) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_SharedFunctionInfo_Script {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_SharedFunctionInfo_Script) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_3d82 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_99d4) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Smi_AllocationSite {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_AllocationSite) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_923b {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_BytecodeArray) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_f77a {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_ac1b) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Smi_Cell {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_Cell) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Smi_Code {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_Code) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Smi_CppGCManagedBase {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_CppGCManagedBase) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_c02b {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_4e56) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Smi_FixedArray_Undefined {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_FixedArray_Undefined) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Smi_FixedArray {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_FixedArray) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Smi_Foreign_Undefined {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_Foreign_Undefined) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_54d2 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_2663) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_8f8e {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_accb) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_0861 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_1e08) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_JSAny {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_JSAny) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_1eb5 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_8d97) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Number {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Number) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_MaybeObject {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_MaybeObject) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Smi_Hole {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_Hole) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_4598 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_a613) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Smi_JSObject {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_JSObject) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Smi_LoadHandler {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_LoadHandler) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_3aa6 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_9f24) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_d500 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_5473) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Smi_PromiseReaction {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_PromiseReaction) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Smi_SharedFunctionInfo {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_SharedFunctionInfo) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Smi_String__ScopeInfo {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_String__ScopeInfo) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Smi_String_ {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_String_) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_9463 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_1f9b) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Smi_WeakArrayList {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_WeakArrayList) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_SourceTextModule_TheHole {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_SourceTextModule_TheHole) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_StackTraceInfo_TheHole {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_StackTraceInfo_TheHole) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_String__Undefined {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_String__Undefined) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_6f09 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_af7b) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Undefined_AccessCheckInfo {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Undefined_AccessCheckInfo) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_a145 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_69f1) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_8eba {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_cc7d) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Undefined_InterceptorInfo {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Undefined_InterceptorInfo) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_Undefined_JSFunction {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_Undefined_JSFunction) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_43b2 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_a4a9) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_bd01 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_afe1) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_WasmCustomMapWrapper_Null {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_WasmCustomMapWrapper_Null) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_2772 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_8a87) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_WeakArrayList_Undefined {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_WeakArrayList_Undefined) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_Union_WeakCell_Undefined {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_Union_WeakCell_Undefined) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_0392 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_efc8) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_WasmCustomMap {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_WasmCustomMap) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_WasmFuncRef {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_WasmFuncRef) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_c9c0 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_WasmInternalFunction) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_WasmModuleObject {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_WasmModuleObject) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_WasmStackObject {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_WasmStackObject) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_2e87 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_WasmSuspenderObject) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_39a5 {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_WasmTrustedInstanceData) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_WeakArrayList {
    #[inline]
    pub unsafe fn store_no_write_barrier(this: *mut Self, value: Tagged_WeakArrayList) {
        Self::Relaxed_Store_no_write_barrier(this, value);
    }
}

impl TaggedMember_ArrayList {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_ArrayList) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Boolean {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Boolean) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_ByteArray {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_ByteArray) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_BytecodeArray_baf2 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_BytecodeArray) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_BytecodeWrapper {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_BytecodeWrapper) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Cell {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Cell) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_ClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_ClosureFeedbackCellArray) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Code_144a {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Code) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Context {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Context) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_CppGCManaged_Duration {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_Duration) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_CppGCManaged_Instant {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_Instant) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_CppGCManaged_PlainDate {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_PlainDate) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_CppGCManaged_PlainDateTime {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_PlainDateTime) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_CppGCManaged_PlainMonthDay {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_PlainMonthDay) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_CppGCManaged_PlainTime {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_PlainTime) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_CppGCManaged_PlainYearMonth {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_PlainYearMonth) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_CppGCManaged_ZonedDateTime {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_ZonedDateTime) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_CppGCManaged_BackingStore {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_BackingStore) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_c12d {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_d84f) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_e0a6 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_99ae) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_CppGCManaged_PluralRulesInternal {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_PluralRulesInternal) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_CppGCManaged_NativeModule {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManaged_NativeModule) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_CppGCManagedBase {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_CppGCManagedBase) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_DependentCode {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_DependentCode) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_EnumCache {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_EnumCache) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_FeedbackCell {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_FeedbackCell) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_FixedArray {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_FixedArray) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_FixedArrayBase {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_FixedArrayBase) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Foreign {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Foreign) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_HeapObject {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_HeapObject) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember_InterceptorInfo {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_InterceptorInfo) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_InternalizedString {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_InternalizedString) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_JSArray {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_JSArray) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_JSArrayBuffer {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_JSArrayBuffer) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_JSFunction {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_JSFunction) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_JSGlobalProxy {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_JSGlobalProxy) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_JSObject {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_JSObject) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_JSPromise {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_JSPromise) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_JSReceiver {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_JSReceiver) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Map {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Map) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Module {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Module) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Name {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Name) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_NameToIndexHashTable {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_NameToIndexHashTable) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_NativeContext {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_NativeContext) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Object) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember_ObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_ObjectBoilerplateDescription) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_ObjectHashTable {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_ObjectHashTable) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_PreparseData {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_PreparseData) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_RegExpDataWrapper {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_RegExpDataWrapper) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Script {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Script) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_SharedFunctionInfo {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_SharedFunctionInfo) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Smi {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Smi) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember_StackTraceInfo {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_StackTraceInfo) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_String_ {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_String_) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_TrustedByteArray_f465 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_TrustedByteArray) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_7b52 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_TrustedFixedArray) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_TurbofanType {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_TurbofanType) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_ArrayList_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_ArrayList_Undefined) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_ByteArray_FixedArray {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_ByteArray_FixedArray) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Cell_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Cell_Undefined) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_CoverageInfo_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_CoverageInfo_Undefined) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_DependentCode_Map {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_DependentCode_Map) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_DescriptorArray_WasmStruct {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_DescriptorArray_WasmStruct) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_07dd {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_bf90) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_7e2d {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_803d) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_0049 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_e64c) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_42ea {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_24bc) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_JSArrayBuffer_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_JSArrayBuffer_Undefined) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_JSCallable {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_JSCallable) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_fc43 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_142c) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_JSFunction_Smi {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_JSFunction_Smi) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_JSFunction_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_JSFunction_Undefined) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_3610 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_0862) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_JSObjectOrUndefined {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_JSObjectOrUndefined) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_JSPromise_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_JSPromise_Undefined) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_JSPrototype {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_JSPrototype) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_JSReceiver_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_JSReceiver_Undefined) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Name_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Name_Undefined) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Null_Weak_Map {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Null_Weak_Map) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Object_Hole {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Object_Hole) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_3116 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_faf3) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_92bb {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_487e) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_ScopeInfo_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_ScopeInfo_Undefined) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_9752 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_0e25) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_SharedFunctionInfo_Script {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_SharedFunctionInfo_Script) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_3d82 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_99d4) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_AllocationSite {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_AllocationSite) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_923b {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_BytecodeArray) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_f77a {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_ac1b) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_Cell {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_Cell) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_Code {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_Code) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_CppGCManagedBase {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_CppGCManagedBase) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_c02b {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_4e56) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_FixedArray_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_FixedArray_Undefined) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_FixedArray {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_FixedArray) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_Foreign_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_Foreign_Undefined) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_54d2 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_2663) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_8f8e {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_accb) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_0861 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_1e08) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_086f {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_5b87) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember_JSAny {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_JSAny) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_1eb5 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_8d97) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Number {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Number) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_MaybeObject {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_MaybeObject) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_Hole {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_Hole) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_4598 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_a613) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_JSObject {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_JSObject) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_LoadHandler {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_LoadHandler) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_3aa6 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_9f24) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember_d500 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_5473) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_PromiseReaction {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_PromiseReaction) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_SharedFunctionInfo {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_SharedFunctionInfo) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_String__ScopeInfo {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_String__ScopeInfo) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_String_ {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_String_) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_9463 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_1f9b) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_0f9b {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_8d14) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember_b24f {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_TrustedObject) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_Undefined) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_WeakArrayList {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_WeakArrayList) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_SourceTextModule_TheHole {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_SourceTextModule_TheHole) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_StackTraceInfo_TheHole {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_StackTraceInfo_TheHole) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_String__Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_String__Undefined) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_6f09 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_af7b) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Undefined_AccessCheckInfo {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Undefined_AccessCheckInfo) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_a145 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_69f1) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_8eba {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_cc7d) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Undefined_InterceptorInfo {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Undefined_InterceptorInfo) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Undefined_JSFunction {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Undefined_JSFunction) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_43b2 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_a4a9) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_bd01 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_afe1) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_WasmCustomMapWrapper_Null {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_WasmCustomMapWrapper_Null) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_2772 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_8a87) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_WeakArrayList_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_WeakArrayList_Undefined) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_WeakCell_Undefined {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_WeakCell_Undefined) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_0392 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_efc8) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_WasmCustomMap {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_WasmCustomMap) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_WasmFuncRef {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_WasmFuncRef) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_c9c0 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_WasmInternalFunction) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_WasmModuleObject {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_WasmModuleObject) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_WasmStackObject {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_WasmStackObject) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_2e87 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_WasmSuspenderObject) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_39a5 {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_WasmTrustedInstanceData) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_WeakArrayList {
    #[inline]
    pub unsafe fn Relaxed_Store_no_write_barrier(this: *mut Self, value: Tagged_WeakArrayList) {
        AsAtomic32::Relaxed_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Context {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_Context) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_FeedbackCell {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_FeedbackCell) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_HeapObject {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_HeapObject) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_Object) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember_SharedFunctionInfo {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_SharedFunctionInfo) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Smi {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_Smi) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember_Union_DescriptorArray_WasmStruct {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_DescriptorArray_WasmStruct) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_993a {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_17a2) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_55dd {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_5e7b) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_92bb {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_487e) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_ByteArray {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_ByteArray) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_923b {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_BytecodeArray) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_MaybeObject {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_MaybeObject) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_JSObject {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_JSObject) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_3aa6 {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_9f24) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember_Union_Smi_String__ScopeInfo {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_String__ScopeInfo) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_9463 {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_1f9b) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_3362 {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_Smi_TrustedByteArray) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_TheHole_JSObject {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_TheHole_JSObject) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_a145 {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_69f1) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_Union_WeakArrayList_Undefined {
    #[inline]
    pub unsafe fn Release_Store_no_write_barrier(this: *mut Self, value: Tagged_Union_WeakArrayList_Undefined) {
        AsAtomic32::Release_Store_u32(
            TaggedImpl_0_u32::ptr_location(this as *mut TaggedImpl_0_u32),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember_ArrayList {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_ArrayList,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_ArrayList(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Boolean {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_Boolean, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_Boolean(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_ByteArray {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_ByteArray,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_ByteArray(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_BytecodeArray_baf2 {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_BytecodeArray,
        mode: WriteBarrierMode,
    ) {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        WriteBarrier::ForProtectedPointer_BytecodeArray(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_BytecodeWrapper {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_BytecodeWrapper,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_BytecodeWrapper(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Cell {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_Cell, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_Cell(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_ClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_ClosureFeedbackCellArray,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_ClosureFeedbackCellArray(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Code_144a {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_Code, mode: WriteBarrierMode) {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        WriteBarrier::ForProtectedPointer_Code(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Context {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_Context, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_Context(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_CppGCManaged_Duration {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_Duration,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_CppGCManaged_Duration(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_CppGCManaged_Instant {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_Instant,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_CppGCManaged_Instant(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_CppGCManaged_PlainDate {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_PlainDate,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_CppGCManaged_PlainDate(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_CppGCManaged_PlainDateTime {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_PlainDateTime,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_CppGCManaged_PlainDateTime(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_CppGCManaged_PlainMonthDay {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_PlainMonthDay,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_CppGCManaged_PlainMonthDay(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_CppGCManaged_PlainTime {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_PlainTime,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_CppGCManaged_PlainTime(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_CppGCManaged_PlainYearMonth {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_PlainYearMonth,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_CppGCManaged_PlainYearMonth(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_CppGCManaged_ZonedDateTime {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_ZonedDateTime,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_CppGCManaged_ZonedDateTime(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_CppGCManaged_BackingStore {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_BackingStore,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_CppGCManaged_BackingStore(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_c12d {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_d84f, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_8787(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_e0a6 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_99ae, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_1052(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_CppGCManaged_PluralRulesInternal {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_PluralRulesInternal,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_CppGCManaged_PluralRulesInternal(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_CppGCManaged_NativeModule {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManaged_NativeModule,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_CppGCManaged_NativeModule(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_CppGCManagedBase {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_CppGCManagedBase,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_CppGCManagedBase(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_DependentCode {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_DependentCode,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_DependentCode(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_EnumCache {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_EnumCache,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_EnumCache(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_FeedbackCell {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_FeedbackCell,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_FeedbackCell(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_FixedArray {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_FixedArray,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_FixedArray(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_FixedArrayBase {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_FixedArrayBase,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_FixedArrayBase(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Foreign {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_Foreign, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_Foreign(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_HeapObject {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_HeapObject,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_HeapObject(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_InterceptorInfo {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_InterceptorInfo,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_InterceptorInfo(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_InternalizedString {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_InternalizedString,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_InternalizedString(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_JSArray {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_JSArray, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_JSArray(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_JSArrayBuffer {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_JSArrayBuffer,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_JSArrayBuffer(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_JSFunction {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_JSFunction,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_JSFunction(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_JSGlobalProxy {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_JSGlobalProxy,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_JSGlobalProxy(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_JSObject {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_JSObject, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_JSObject(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_JSPromise {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_JSPromise,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_JSPromise(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_JSReceiver {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_JSReceiver,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_JSReceiver(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Map {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_Map, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_Map(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Module {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_Module, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_Module(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Name {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_Name, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_Name(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_NameToIndexHashTable {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_NameToIndexHashTable,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_NameToIndexHashTable(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_NativeContext {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_NativeContext,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_NativeContext(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Object {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_Object, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_Object(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_ObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_ObjectBoilerplateDescription,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_ObjectBoilerplateDescription(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_ObjectHashTable {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_ObjectHashTable,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_ObjectHashTable(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_PreparseData {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_PreparseData,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_PreparseData(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_RegExpDataWrapper {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_RegExpDataWrapper,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_RegExpDataWrapper(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Script {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_Script, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_Script(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_SharedFunctionInfo {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_SharedFunctionInfo,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_SharedFunctionInfo(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_StackTraceInfo {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_StackTraceInfo,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_StackTraceInfo(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_String_ {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_String_, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_String_(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_TrustedByteArray_f465 {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_TrustedByteArray,
        mode: WriteBarrierMode,
    ) {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        WriteBarrier::ForProtectedPointer_TrustedByteArray(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_7b52 {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_TrustedFixedArray,
        mode: WriteBarrierMode,
    ) {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        WriteBarrier::ForProtectedPointer_TrustedFixedArray(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_TurbofanType {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_TurbofanType,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_TurbofanType(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_ArrayList_Undefined {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_ArrayList_Undefined,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_ArrayList_Undefined(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_ByteArray_FixedArray {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_ByteArray_FixedArray,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_ByteArray_FixedArray(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Cell_Undefined {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Cell_Undefined,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Cell_Undefined(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_CoverageInfo_Undefined {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_CoverageInfo_Undefined,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_CoverageInfo_Undefined(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_DependentCode_Map {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_DependentCode_Map,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_DependentCode_Map(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_DescriptorArray_WasmStruct {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_DescriptorArray_WasmStruct,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_DescriptorArray_WasmStruct(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_07dd {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_bf90, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_c212(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_7e2d {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_803d, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_4c06(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_0049 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_e64c, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_e848(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_42ea {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_24bc, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_1293(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_993a {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_17a2, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_048d(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_JSArrayBuffer_Undefined {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_JSArrayBuffer_Undefined,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_JSArrayBuffer_Undefined(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_JSCallable {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_JSCallable,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_JSCallable(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_fc43 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_142c, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_304a(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_JSFunction_Smi {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_JSFunction_Smi,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_JSFunction_Smi(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_JSFunction_Undefined {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_JSFunction_Undefined,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_JSFunction_Undefined(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_3610 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_0862, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_9730(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_JSObjectOrUndefined {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_JSObjectOrUndefined,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_JSObjectOrUndefined(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_JSPromise_Undefined {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_JSPromise_Undefined,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_JSPromise_Undefined(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_55dd {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_5e7b, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_0151(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_JSPrototype {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_JSPrototype,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_JSPrototype(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_JSReceiver_Undefined {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_JSReceiver_Undefined,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_JSReceiver_Undefined(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Name_Undefined {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Name_Undefined,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Name_Undefined(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Null_Weak_Map {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Null_Weak_Map,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Null_Weak_Map(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Object_Hole {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Object_Hole,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Object_Hole(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_3116 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_faf3, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_b739(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_92bb {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_487e, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_3ca3(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_ScopeInfo_Undefined {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_ScopeInfo_Undefined,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_ScopeInfo_Undefined(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_9752 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_0e25, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_f998(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_SharedFunctionInfo_Script {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_SharedFunctionInfo_Script,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_SharedFunctionInfo_Script(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_3d82 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_99d4, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_326c(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_AllocationSite {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_AllocationSite,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_AllocationSite(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_ByteArray {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_ByteArray,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_ByteArray(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_923b {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_BytecodeArray,
        mode: WriteBarrierMode,
    ) {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        WriteBarrier::ForProtectedPointer_Union_Smi_BytecodeArray(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_f77a {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_ac1b, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_b48c(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_Cell {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_Cell,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_Cell(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_Code {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_Code,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_Code(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_CppGCManagedBase {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_CppGCManagedBase,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_CppGCManagedBase(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_c02b {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_4e56, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_29de(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_FixedArray_Undefined {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_FixedArray_Undefined,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_FixedArray_Undefined(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_FixedArray {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_FixedArray,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_FixedArray(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_Foreign_Undefined {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_Foreign_Undefined,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_Foreign_Undefined(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_54d2 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_2663, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_8521(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_8f8e {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_accb, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_9367(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_0861 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_1e08, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_ac89(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_086f {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_5b87, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_4074(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_JSAny {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_JSAny, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_JSAny(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_1eb5 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_8d97, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_7b84(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Number {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_Number, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_Number(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_MaybeObject {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_MaybeObject,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_MaybeObject(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_Hole {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_Hole,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_Hole(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_4598 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_a613, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_b110(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_JSObject {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_JSObject,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_JSObject(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_LoadHandler {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_LoadHandler,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_LoadHandler(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_3aa6 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_9f24, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_0bb9(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_d500 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_5473, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_43f4(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_PromiseReaction {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_PromiseReaction,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_PromiseReaction(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_SharedFunctionInfo {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_SharedFunctionInfo,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_SharedFunctionInfo(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_String__ScopeInfo {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_String__ScopeInfo,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_String__ScopeInfo(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_String_ {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_String_,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_String_(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_9463 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_1f9b, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_abd8(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_3362 {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_TrustedByteArray,
        mode: WriteBarrierMode,
    ) {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        WriteBarrier::ForProtectedPointer_Union_Smi_TrustedByteArray(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_0f9b {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_8d14, mode: WriteBarrierMode) {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        WriteBarrier::ForProtectedPointer_080e(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_b24f {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_TrustedObject,
        mode: WriteBarrierMode,
    ) {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        WriteBarrier::ForProtectedPointer_Union_Smi_TrustedObject(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_Undefined {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_Undefined,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_Undefined(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Smi_WeakArrayList {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Smi_WeakArrayList,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Smi_WeakArrayList(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_SourceTextModule_TheHole {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_SourceTextModule_TheHole,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_SourceTextModule_TheHole(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_StackTraceInfo_TheHole {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_StackTraceInfo_TheHole,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_StackTraceInfo_TheHole(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_String__Undefined {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_String__Undefined,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_String__Undefined(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_6f09 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_af7b, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_a477(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_TheHole_JSObject {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_TheHole_JSObject,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_TheHole_JSObject(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Undefined_AccessCheckInfo {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Undefined_AccessCheckInfo,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Undefined_AccessCheckInfo(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_a145 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_69f1, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_f2b6(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_8eba {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_cc7d, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_7a95(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Undefined_InterceptorInfo {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Undefined_InterceptorInfo,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Undefined_InterceptorInfo(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_Undefined_JSFunction {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_Undefined_JSFunction,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_Undefined_JSFunction(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_43b2 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_a4a9, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_c783(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_bd01 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_afe1, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_f4ff(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_WasmCustomMapWrapper_Null {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_WasmCustomMapWrapper_Null,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_WasmCustomMapWrapper_Null(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_2772 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_8a87, mode: WriteBarrierMode) {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        WriteBarrier::ForProtectedPointer_f265(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_WeakArrayList_Undefined {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_WeakArrayList_Undefined,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_WeakArrayList_Undefined(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_Union_WeakCell_Undefined {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_Union_WeakCell_Undefined,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_Union_WeakCell_Undefined(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_0392 {
    #[inline]
    pub unsafe fn WriteBarrier(this: *mut Self, host: *mut HeapObject, value: Tagged_efc8, mode: WriteBarrierMode) {
        WriteBarrier::ForValue_97ba(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_WasmCustomMap {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmCustomMap,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_WasmCustomMap(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_WasmFuncRef {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmFuncRef,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_WasmFuncRef(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_c9c0 {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmInternalFunction,
        mode: WriteBarrierMode,
    ) {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        WriteBarrier::ForProtectedPointer_WasmInternalFunction(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_WasmModuleObject {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmModuleObject,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_WasmModuleObject(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_WasmStackObject {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmStackObject,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_WasmStackObject(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_2e87 {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmSuspenderObject,
        mode: WriteBarrierMode,
    ) {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        WriteBarrier::ForProtectedPointer_WasmSuspenderObject(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_39a5 {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WasmTrustedInstanceData,
        mode: WriteBarrierMode,
    ) {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        WriteBarrier::ForProtectedPointer_WasmTrustedInstanceData(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl TaggedMember_WeakArrayList {
    #[inline]
    pub unsafe fn WriteBarrier(
        this: *mut Self,
        host: *mut HeapObject,
        value: Tagged_WeakArrayList,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::ForValue_WeakArrayList(host, this as *mut TaggedImpl_0_u32, value, mode);
    }
}

impl internal_SmiBitFieldMember_Flags_08213 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: CallSiteInfo_Flags) {
        *(this as *mut TaggedMember_Smi) = TaggedMember_Smi::new();
        Self::store(this, value);
    }
}

impl internal_SmiBitFieldMember_Flags_9889c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: ModuleRequest_Flags) {
        *(this as *mut TaggedMember_Smi) = TaggedMember_Smi::new();
        Self::store(this, value);
    }
}

impl internal_SmiBitFieldMember_Flags_6365e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: PropertyDescriptorObject_Flags) {
        *(this as *mut TaggedMember_Smi) = TaggedMember_Smi::new();
        Self::store(this, value);
    }
}

impl internal_SmiBitFieldMember_Flags_4070a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: PrototypeInfo_Flags) {
        *(this as *mut TaggedMember_Smi) = TaggedMember_Smi::new();
        Self::store(this, value);
    }
}

impl internal_SmiBitFieldMember_Flags_c4746 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: StackFrameInfo_Flags) {
        *(this as *mut TaggedMember_Smi) = TaggedMember_Smi::new();
        Self::store(this, value);
    }
}

impl internal_SmiBitFieldMember_Flags_384b5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: Script_Flags, p2: RelaxedStoreTag) {
        *(this as *mut TaggedMember_Smi) = TaggedMember_Smi::new();
        Self::Relaxed_Store(this, value);
    }
}

impl internal_SmiBitFieldMember_Flags_08213 {
    #[inline]
    pub unsafe fn load(self) -> CallSiteInfo_Flags {
        CallSiteInfo_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl SmiBitFieldMember_DebuggerHints {
    #[inline]
    pub unsafe fn load(self) -> DebugInfo_DebuggerHints {
        DebugInfo_DebuggerHints::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl SmiBitFieldMember_Bits {
    #[inline]
    pub unsafe fn load(self) -> IrRegExpData_Bits {
        IrRegExpData_Bits::new_u32(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl internal_SmiBitFieldMember_Flags_a80bf {
    #[inline]
    pub unsafe fn load(self) -> JSDateTimeFormat_Flags {
        JSDateTimeFormat_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl internal_SmiBitFieldMember_Flags_03d63 {
    #[inline]
    pub unsafe fn load(self) -> JSDisplayNames_Flags {
        JSDisplayNames_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl SmiBitFieldMember_Status {
    #[inline]
    pub unsafe fn load(self) -> JSDisposableStackBase_Status {
        JSDisposableStackBase_Status::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.load().base,
        )))
    }
}

impl SmiBitFieldMember_DisplayFlags {
    #[inline]
    pub unsafe fn load(self) -> JSDurationFormat_DisplayFlags {
        JSDurationFormat_DisplayFlags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.load().base,
        )))
    }
}

impl SmiBitFieldMember_StyleFlags {
    #[inline]
    pub unsafe fn load(self) -> JSDurationFormat_StyleFlags {
        JSDurationFormat_StyleFlags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.load().base,
        )))
    }
}

impl internal_SmiBitFieldMember_Flags_1f3af {
    #[inline]
    pub unsafe fn load(self) -> JSFinalizationRegistry_Flags {
        JSFinalizationRegistry_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.load().base,
        )))
    }
}

impl internal_SmiBitFieldMember_Flags_f9c6d {
    #[inline]
    pub unsafe fn load(self) -> JSListFormat_Flags {
        JSListFormat_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl internal_SmiBitFieldMember_Flags_a8d33 {
    #[inline]
    pub unsafe fn load(self) -> JSPluralRules_Flags {
        JSPluralRules_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl internal_SmiBitFieldMember_Flags_2f7be {
    #[inline]
    pub unsafe fn load(self) -> JSPromise_Flags {
        JSPromise_Flags::new_u32(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl internal_SmiBitFieldMember_Flags_73bb8 {
    #[inline]
    pub unsafe fn load(self) -> JSRelativeTimeFormat_Flags {
        JSRelativeTimeFormat_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            self.base.load().base,
        )))
    }
}

impl internal_SmiBitFieldMember_Flags_89eaa {
    #[inline]
    pub unsafe fn load(self) -> JSSegmentIterator_Flags {
        JSSegmentIterator_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl internal_SmiBitFieldMember_Flags_38bf5 {
    #[inline]
    pub unsafe fn load(self) -> JSSegmenter_Flags {
        JSSegmenter_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl internal_SmiBitFieldMember_Flags_538e1 {
    #[inline]
    pub unsafe fn load(self) -> JSSegments_Flags {
        JSSegments_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl internal_SmiBitFieldMember_Flags_9889c {
    #[inline]
    pub unsafe fn load(self) -> ModuleRequest_Flags {
        ModuleRequest_Flags::new_u32(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl internal_SmiBitFieldMember_Flags_cb3ee {
    #[inline]
    pub unsafe fn load(self) -> ObjectTemplateInfo_Flags {
        ObjectTemplateInfo_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl internal_SmiBitFieldMember_Flags_4070a {
    #[inline]
    pub unsafe fn load(self) -> PrototypeInfo_Flags {
        PrototypeInfo_Flags::new_u32(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl internal_SmiBitFieldMember_Flags_bf934 {
    #[inline]
    pub unsafe fn load(self) -> SourceTextModule_Flags {
        SourceTextModule_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl internal_SmiBitFieldMember_Flags_c4746 {
    #[inline]
    pub unsafe fn load(self) -> StackFrameInfo_Flags {
        StackFrameInfo_Flags::new_u32(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl internal_SmiBitFieldMember_Flags_ae3b6 {
    #[inline]
    pub unsafe fn load(self) -> TemplateInfo_Flags {
        TemplateInfo_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(self.base.load().base)))
    }
}

impl internal_SmiBitFieldMember_Flags_08213 {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: CallSiteInfo_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember_DebuggerHints {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: DebugInfo_DebuggerHints) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember_Bits {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: IrRegExpData_Bits) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_a80bf {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSDateTimeFormat_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_03d63 {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSDisplayNames_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember_Status {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSDisposableStackBase_Status) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember_DisplayFlags {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSDurationFormat_DisplayFlags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember_StyleFlags {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSDurationFormat_StyleFlags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_1f3af {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSFinalizationRegistry_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_f9c6d {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSListFormat_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_a8d33 {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSPluralRules_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_2f7be {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSPromise_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_73bb8 {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSRelativeTimeFormat_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_89eaa {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSSegmentIterator_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_38bf5 {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSSegmenter_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_538e1 {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSSegments_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_9889c {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: ModuleRequest_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_cb3ee {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: ObjectTemplateInfo_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_6365e {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: PropertyDescriptorObject_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_4070a {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: PrototypeInfo_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_bf934 {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: SourceTextModule_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_c4746 {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: StackFrameInfo_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_ae3b6 {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: TemplateInfo_Flags) {
        TaggedMember_Smi::store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_3857d {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> DebugInfo_Flags {
        DebugInfo_Flags::new(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            TaggedMember_Smi::Relaxed_Load(this as *const TaggedMember_Smi).base,
        )))
    }
}

impl internal_SmiBitFieldMember_Flags_384b5 {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> Script_Flags {
        Script_Flags::new_u32(Smi::To31BitPattern(Tagged_Object::new_TaggedImpl_1_usize(
            TaggedMember_Smi::Relaxed_Load(this as *const TaggedMember_Smi).base,
        )))
    }
}

impl internal_SmiBitFieldMember_Flags_3857d {
    #[inline]
    pub unsafe fn Relaxed_Store(this: *mut Self, value: DebugInfo_Flags) {
        TaggedMember_Smi::Relaxed_Store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl internal_SmiBitFieldMember_Flags_384b5 {
    #[inline]
    pub unsafe fn Relaxed_Store(this: *mut Self, value: Script_Flags) {
        TaggedMember_Smi::Relaxed_Store_no_write_barrier(
            this as *mut TaggedMember_Smi,
            Smi::From31BitPattern(value.base.value() as i32),
        );
    }
}

impl TaggedField_ByteArray_92 {
    // static
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(92).wrapping_add(offset as usize)
    }
}

impl TaggedField_Code_4_2c4d {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(4).wrapping_add(offset as usize)
    }
}

impl TaggedField_CodeWrapper_16 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(16).wrapping_add(offset as usize)
    }
}

impl TaggedField_FixedArray_100 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(100).wrapping_add(offset as usize)
    }
}

impl TaggedField_FixedArray_112 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(112).wrapping_add(offset as usize)
    }
}

impl TaggedField_FixedArray_116 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(116).wrapping_add(offset as usize)
    }
}

impl TaggedField_FixedArray_120 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(120).wrapping_add(offset as usize)
    }
}

impl TaggedField_FixedArray_124 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(124).wrapping_add(offset as usize)
    }
}

impl TaggedField_FixedArray_16 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(16).wrapping_add(offset as usize)
    }
}

impl TaggedField_FixedArray_76 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(76).wrapping_add(offset as usize)
    }
}

impl TaggedField_FixedArray_88 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(88).wrapping_add(offset as usize)
    }
}

impl TaggedField_FixedArray_96 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(96).wrapping_add(offset as usize)
    }
}

impl TaggedField_FixedUInt32Array_20 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(20).wrapping_add(offset as usize)
    }
}

impl TaggedField_e74b {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(20).wrapping_add(offset as usize)
    }
}

impl TaggedField_Map {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }
}

impl TaggedField_Map_8 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(8).wrapping_add(offset as usize)
    }
}

impl TaggedField_MapWord {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }
}

impl TaggedField_NativeContext_84 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(84).wrapping_add(offset as usize)
    }
}

impl TaggedField_Object {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }
}

impl TaggedField_Object_0_418d {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }
}

impl TaggedField_Object_12 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(12).wrapping_add(offset as usize)
    }
}

impl TaggedField_Object_16 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(16).wrapping_add(offset as usize)
    }
}

impl TaggedField_Object_20_25a8 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(20).wrapping_add(offset as usize)
    }
}

impl TaggedField_Object_20 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(20).wrapping_add(offset as usize)
    }
}

impl TaggedField_Object_4_0f57 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(4).wrapping_add(offset as usize)
    }
}

impl TaggedField_Object_8_e7f9 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(8).wrapping_add(offset as usize)
    }
}

impl TaggedField_Object_80 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(80).wrapping_add(offset as usize)
    }
}

impl TaggedField_d7c5 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }
}

impl TaggedField_0792 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }
}

impl TaggedField_Smi_4 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(4).wrapping_add(offset as usize)
    }
}

impl TaggedField_Smi_8 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(8).wrapping_add(offset as usize)
    }
}

impl TaggedField_String__12 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(12).wrapping_add(offset as usize)
    }
}

impl TaggedField_TrustedByteArray_6027 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }
}

impl TaggedField_TrustedByteArray_9d67 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(8).wrapping_add(offset as usize)
    }
}

impl TaggedField_5da4 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }
}

impl TaggedField_cdcb {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }
}

impl TaggedField_be00 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }
}

impl TaggedField_7444 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }
}

impl TaggedField_TrustedObject_0_4572 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }
}

impl TaggedField_192d {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }
}

impl TaggedField_JSAny {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }
}

impl TaggedField_5a8d {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }
}

impl TaggedField_8fb2 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(offset as usize)
    }
}

impl TaggedField_WasmInstanceObject_80 {
    #[inline]
    pub unsafe fn address(host: Tagged_HeapObject, offset: i32) -> usize {
        host.address().wrapping_add(80).wrapping_add(offset as usize)
    }
}

impl TaggedField_ByteArray_92 {
    // static
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_Code_4_2c4d {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_CodeWrapper_16 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_FixedArray_100 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_FixedArray_112 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_FixedArray_116 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_FixedArray_120 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_FixedArray_124 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_FixedArray_16 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_FixedArray_76 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_FixedArray_88 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_FixedArray_96 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_FixedUInt32Array_20 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_e74b {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_Map {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_Map_8 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_MapWord {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_NativeContext_84 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_Object {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_Object_0_418d {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_Object_12 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_Object_16 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_Object_20_25a8 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_Object_20 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_Object_4_0f57 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_Object_8_e7f9 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_Object_80 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_d7c5 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_0792 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_Smi_4 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_Smi_8 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_String__12 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_TrustedByteArray_6027 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_TrustedByteArray_9d67 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_5da4 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_cdcb {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_be00 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_7444 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_TrustedObject_0_4572 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_192d {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_JSAny {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_5a8d {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_8fb2 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_WasmInstanceObject_80 {
    #[inline]
    pub unsafe fn location(host: Tagged_HeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }
}

impl TaggedField_ByteArray_92 {
    // static
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_CodeWrapper_16 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_FixedArray_100 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_FixedArray_112 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_FixedArray_116 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_FixedArray_120 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_FixedArray_124 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_FixedArray_16 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_FixedArray_76 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_FixedArray_88 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_FixedArray_96 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_FixedUInt32Array_20 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_e74b {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        ExternalCodeCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedField_Map_8 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_MapWord {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_NativeContext_84 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_Object {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_Object_0_418d {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedField_Object_12 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_Object_16 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_Object_20_25a8 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        ExternalCodeCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedField_Object_20 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_Object_80 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_d7c5 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedField_0792 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedField_String__12 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_TrustedByteArray_6027 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedField_5da4 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedField_cdcb {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedField_be00 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedField_7444 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedField_TrustedObject_0_4572 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedField_192d {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedField_JSAny {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_5a8d {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedField_8fb2 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize {
        TrustedSpaceCompressionScheme::DecompressTagged(tagged_value)
    }
}

impl TaggedField_WasmInstanceObject_80 {
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }
}

impl TaggedField_ByteArray_92 {
    // static
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_Code_4_2c4d {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedField_CodeWrapper_16 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_FixedArray_100 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_FixedArray_112 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_FixedArray_116 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_FixedArray_120 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_FixedArray_124 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_FixedArray_16 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_FixedArray_76 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_FixedArray_88 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_FixedArray_96 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_FixedUInt32Array_20 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_Map {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_Map_8 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_MapWord {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_NativeContext_84 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_Object {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_Object_0_418d {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedField_Object_12 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_Object_16 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_Object_20_25a8 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { ExternalCodeCompressionScheme::CompressObject(value) }
}

impl TaggedField_Object_20 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_Object_4_0f57 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedField_Object_8_e7f9 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedField_Smi_4 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_Smi_8 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_String__12 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_TrustedByteArray_9d67 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedField_TrustedObject_0_4572 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { TrustedSpaceCompressionScheme::CompressObject(value) }
}

impl TaggedField_WasmInstanceObject_80 {
    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionScheme::CompressObject(value) }
}

impl TaggedField_ByteArray_92 {
    // static
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_ByteArray {
        let value = *Self::location(host, offset);
        Tagged_ByteArray::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_CodeWrapper_16 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_CodeWrapper {
        let value = *Self::location(host, offset);
        Tagged_CodeWrapper::new(Self::tagged_to_full(value))
    }
}

impl TaggedField_FixedArray_100 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_FixedArray {
        let value = *Self::location(host, offset);
        Tagged_FixedArray::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_FixedArray_112 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_FixedArray {
        let value = *Self::location(host, offset);
        Tagged_FixedArray::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_FixedArray_116 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_FixedArray {
        let value = *Self::location(host, offset);
        Tagged_FixedArray::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_FixedArray_120 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_FixedArray {
        let value = *Self::location(host, offset);
        Tagged_FixedArray::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_FixedArray_124 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_FixedArray {
        let value = *Self::location(host, offset);
        Tagged_FixedArray::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_FixedArray_16 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_FixedArray {
        let value = *Self::location(host, offset);
        Tagged_FixedArray::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_FixedArray_76 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_FixedArray {
        let value = *Self::location(host, offset);
        Tagged_FixedArray::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_FixedArray_88 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_FixedArray {
        let value = *Self::location(host, offset);
        Tagged_FixedArray::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_FixedArray_96 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_FixedArray {
        let value = *Self::location(host, offset);
        Tagged_FixedArray::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_FixedUInt32Array_20 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_FixedUInt32Array {
        let value = *Self::location(host, offset);
        Tagged_FixedUInt32Array::new(Self::tagged_to_full(value))
    }
}

impl TaggedField_e74b {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_InstructionStream {
        let value = *Self::location(host, offset);
        Tagged_InstructionStream::new(Self::tagged_to_full(value))
    }
}

impl TaggedField_Map_8 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_Map {
        let value = *Self::location(host, offset);
        Tagged_Map::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_NativeContext_84 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_NativeContext {
        let value = *Self::location(host, offset);
        Tagged_NativeContext::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_Object {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_Object {
        let value = *Self::location(host, offset);
        Tagged_Object::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_Object_0_418d {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_Object {
        let value = *Self::location(host, offset);
        Tagged_Object::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_Object_12 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_Object {
        let value = *Self::location(host, offset);
        Tagged_Object::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_Object_16 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_Object {
        let value = *Self::location(host, offset);
        Tagged_Object::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_Object_20_25a8 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_Object {
        let value = *Self::location(host, offset);
        Tagged_Object::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_Object_20 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_Object {
        let value = *Self::location(host, offset);
        Tagged_Object::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_Object_80 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_Object {
        let value = *Self::location(host, offset);
        Tagged_Object::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_d7c5 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_ProtectedFixedArray {
        let value = *Self::location(host, offset);
        Tagged_ProtectedFixedArray::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_0792 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_ProtectedWeakFixedArray {
        let value = *Self::location(host, offset);
        Tagged_ProtectedWeakFixedArray::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_String__12 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_String_ {
        let value = *Self::location(host, offset);
        Tagged_String_::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_TrustedByteArray_6027 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_TrustedByteArray {
        let value = *Self::location(host, offset);
        Tagged_TrustedByteArray::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_5da4 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_TrustedFixedAddressArray {
        let value = *Self::location(host, offset);
        Tagged_TrustedFixedAddressArray::new(Self::tagged_to_full(value))
    }
}

impl TaggedField_cdcb {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_TrustedFixedArray {
        let value = *Self::location(host, offset);
        Tagged_TrustedFixedArray::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_be00 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_7ba8 {
        let value = *Self::location(host, offset);
        Tagged_7ba8::new(Self::tagged_to_full(value))
    }
}

impl TaggedField_7444 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_TrustedManaged_NativeModule {
        let value = *Self::location(host, offset);
        Tagged_TrustedManaged_NativeModule::new(Self::tagged_to_full(value))
    }
}

impl TaggedField_TrustedObject_0_4572 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_TrustedObject {
        let value = *Self::location(host, offset);
        Tagged_TrustedObject::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_192d {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_TrustedPodArray_WireBytesRef {
        let value = *Self::location(host, offset);
        Tagged_TrustedPodArray_WireBytesRef::new(Self::tagged_to_full(value))
    }
}

impl TaggedField_5a8d {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_WasmDispatchTable {
        let value = *Self::location(host, offset);
        Tagged_WasmDispatchTable::new_usize(Self::tagged_to_full(value))
    }
}

impl TaggedField_8fb2 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_WasmDispatchTableForImports {
        let value = *Self::location(host, offset);
        Tagged_WasmDispatchTableForImports::new(Self::tagged_to_full(value))
    }
}

impl TaggedField_WasmInstanceObject_80 {
    #[inline]
    pub unsafe fn load(host: Tagged_HeapObject, offset: i32) -> Tagged_WasmInstanceObject {
        let value = *Self::location(host, offset);
        Tagged_WasmInstanceObject::new(Self::tagged_to_full(value))
    }
}

impl TaggedField_ByteArray_92 {
    // static
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_ByteArray) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_CodeWrapper_16 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_CodeWrapper) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_FixedArray_100 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_FixedArray) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_FixedArray_112 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_FixedArray) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_FixedArray_116 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_FixedArray) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_FixedArray_120 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_FixedArray) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_FixedArray_124 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_FixedArray) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_FixedArray_16 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_FixedArray) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_FixedArray_76 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_FixedArray) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_FixedArray_88 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_FixedArray) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_FixedArray_96 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_FixedArray) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_FixedUInt32Array_20 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_FixedUInt32Array) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_Map_8 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_Map) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_NativeContext_84 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_NativeContext) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_Object_12 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_Object) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_Object_16 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_Object) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_Object_20 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_Object) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_String__12 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_String_) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_WasmInstanceObject_80 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, value: Tagged_WasmInstanceObject) { Self::Relaxed_Store(host, value); }
}

impl TaggedField_Object {
    // static
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, offset: i32, value: Tagged_Object) {
        Self::Relaxed_Store(host, offset, value);
    }
}

impl TaggedField_Object_0_418d {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, offset: i32, value: Tagged_Object) {
        Self::Relaxed_Store(host, offset, value);
    }
}

impl TaggedField_TrustedObject_0_4572 {
    #[inline]
    pub unsafe fn store(host: Tagged_HeapObject, offset: i32, value: Tagged_TrustedObject) {
        Self::Relaxed_Store(host, offset, value);
    }
}

impl TaggedField_e74b {
    // static
    #[inline]
    pub unsafe fn Relaxed_Load(host: Tagged_HeapObject, offset: i32) -> Tagged_InstructionStream {
        let value = AsAtomic32::Relaxed_Load_u32(Self::location(host, offset)) as i32;
        Tagged_InstructionStream::new(Self::tagged_to_full(value as u32))
    }
}

impl TaggedField_Object {
    #[inline]
    pub unsafe fn Relaxed_Load(host: Tagged_HeapObject, offset: i32) -> Tagged_Object {
        let value = AsAtomic32::Relaxed_Load_u32(Self::location(host, offset)) as i32;
        Tagged_Object::new_usize(Self::tagged_to_full(value as u32))
    }
}

impl TaggedField_JSAny {
    #[inline]
    pub unsafe fn Relaxed_Load(host: Tagged_HeapObject, offset: i32) -> Tagged_JSAny {
        let value = AsAtomic32::Relaxed_Load_u32(Self::location(host, offset)) as i32;
        Tagged_JSAny::new_usize(Self::tagged_to_full(value as u32))
    }
}

impl TaggedField_MapWord {
    // static
    #[inline]
    pub unsafe fn Relaxed_Load_Map_Word(host: Tagged_HeapObject) -> MapWord {
        let value = AsAtomic32::Relaxed_Load_u32(Self::location(host, 0)) as i32;
        MapWord::new(Self::tagged_to_full(value as u32))
    }
}

impl TaggedField_Map {
    // static
    #[inline]
    pub unsafe fn Relaxed_Store_Map_Word(host: Tagged_HeapObject, value: Tagged_Map) {
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(value.base.base.ptr()));
    }
}

impl TaggedField_MapWord {
    #[inline]
    pub unsafe fn Relaxed_Store_Map_Word(host: Tagged_HeapObject, value: MapWord) {
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(value.ptr()));
    }
}

impl TaggedField_ByteArray_92 {
    // static
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_ByteArray) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_CodeWrapper_16 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_CodeWrapper) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_FixedArray_100 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_FixedArray) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_FixedArray_112 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_FixedArray) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_FixedArray_116 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_FixedArray) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_FixedArray_120 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_FixedArray) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_FixedArray_124 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_FixedArray) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_FixedArray_16 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_FixedArray) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_FixedArray_76 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_FixedArray) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_FixedArray_88 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_FixedArray) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_FixedArray_96 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_FixedArray) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_FixedUInt32Array_20 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_FixedUInt32Array) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_Map_8 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_Map) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_NativeContext_84 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_NativeContext) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_Object_12 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_Object) {
        let ptr: usize = value.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_Object_16 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_Object) {
        let ptr: usize = value.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_Object_20 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_Object) {
        let ptr: usize = value.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_Object_4_0f57 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_Object) {
        let ptr: usize = value.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_Object_8_e7f9 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_Object) {
        let ptr: usize = value.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_Smi_4 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_Smi) {
        let ptr: usize = value.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_Smi_8 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_Smi) {
        let ptr: usize = value.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_String__12 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_String_) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_TrustedByteArray_9d67 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_TrustedByteArray) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_WasmInstanceObject_80 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, value: Tagged_WasmInstanceObject) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_Object {
    // static
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, offset: i32, value: Tagged_Object) {
        let ptr: usize = value.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, offset), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_Object_0_418d {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, offset: i32, value: Tagged_Object) {
        let ptr: usize = value.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, offset), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_TrustedObject_0_4572 {
    #[inline]
    pub unsafe fn Relaxed_Store(host: Tagged_HeapObject, offset: i32, value: Tagged_TrustedObject) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Relaxed_Store_u32(Self::location(host, offset), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_Object {
    // static
    #[inline]
    pub unsafe fn Acquire_Load(host: Tagged_HeapObject, offset: i32) -> Tagged_Object {
        let value = AsAtomic32::Acquire_Load_u32(Self::location(host, offset)) as i32;
        Tagged_Object::new_usize(Self::tagged_to_full(value as u32))
    }
}

impl TaggedField_MapWord {
    // static
    #[inline]
    pub unsafe fn Acquire_Load_No_Unpack(host: Tagged_HeapObject, offset: i32) -> MapWord {
        let value = AsAtomic32::Acquire_Load_u32(Self::location(host, offset)) as i32;
        MapWord::new(Self::tagged_to_full(value as u32))
    }
}

impl TaggedField_Code_4_2c4d {
    // static
    #[inline]
    pub unsafe fn Release_Store(host: Tagged_HeapObject, value: Tagged_Code) {
        let ptr: usize = value.base.base.ptr();
        AsAtomic32::Release_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_Object_20_25a8 {
    #[inline]
    pub unsafe fn Release_Store(host: Tagged_HeapObject, value: Tagged_Object) {
        let ptr: usize = value.base.ptr();
        AsAtomic32::Release_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_Smi_4 {
    #[inline]
    pub unsafe fn Release_Store(host: Tagged_HeapObject, value: Tagged_Smi) {
        let ptr: usize = value.base.ptr();
        AsAtomic32::Release_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }
}

impl TaggedField_MapWord {
    // static
    #[inline]
    pub unsafe fn Release_Store_Map_Word(host: Tagged_HeapObject, value: MapWord) {
        let ptr: usize = value.ptr();
        AsAtomic32::Release_Store_u32(Self::location(host, 0), Self::full_to_tagged(ptr));
    }

    // static
    #[inline]
    pub unsafe fn Relaxed_CompareAndSwap(host: Tagged_HeapObject, old: MapWord, value: MapWord) -> u32 {
        let old_value = Self::full_to_tagged(old.ptr());
        let new_value = Self::full_to_tagged(value.ptr());
        let result = AsAtomic32::Relaxed_CompareAndSwap_u32(Self::location(host, 0), old_value, new_value);
        result
    }
}

impl TaggedField_Object {
    // static
    #[inline]
    pub unsafe fn SeqCst_Load(host: Tagged_HeapObject, offset: i32) -> Tagged_Object {
        let value = AsAtomic32::SeqCst_Load_u32(Self::location(host, offset)) as i32;
        Tagged_Object::new_usize(Self::tagged_to_full(value as u32))
    }
}

impl JSDispatchHandleMember {
    #[inline]
    pub unsafe fn Relaxed_Load(this: *const Self) -> JSDispatchHandle {
        JSDispatchHandle::base_new_u32_ref_ab1dd(__atomic_base_u32_0::load(
            &raw const (*this).storage_.base.base,
            memory_order_relaxed,
        ))
    }

    #[inline]
    pub unsafe fn Acquire_Load(this: *const Self) -> JSDispatchHandle {
        JSDispatchHandle::base_new_u32_ref_ab1dd(__atomic_base_u32_0::load(
            &raw const (*this).storage_.base.base,
            memory_order_acquire,
        ))
    }

    #[inline]
    pub unsafe fn Relaxed_Clear(this: *mut Self) {
        __atomic_base_u32_0::store(&raw mut (*this).storage_.base.base, 0, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn Release_Store(
        this: *mut Self,
        host: *mut HeapObject,
        mut handle: JSDispatchHandle,
        mode: WriteBarrierMode,
    ) {
        __atomic_base_u32_0::store(
            &raw mut (*this).storage_.base.base,
            *JSDispatchHandle::base_value_d5577(&raw mut handle),
            memory_order_release,
        );
        WriteBarrier::ForJSDispatchHandle(host, handle, mode);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_ArrayList {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Boolean {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_ByteArray {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_BytecodeArray_baf2 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_BytecodeWrapper {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Cell {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_ClosureFeedbackCellArray {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Code_144a {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Context {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_CppGCManaged_Duration {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_CppGCManaged_Instant {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_CppGCManaged_PlainDate {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_CppGCManaged_PlainDateTime {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_CppGCManaged_PlainMonthDay {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_CppGCManaged_PlainTime {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_CppGCManaged_PlainYearMonth {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_CppGCManaged_ZonedDateTime {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_CppGCManaged_BackingStore {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_c12d {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_e0a6 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_CppGCManaged_PluralRulesInternal {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_CppGCManaged_NativeModule {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_CppGCManagedBase {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_DependentCode {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_EnumCache {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_FeedbackCell {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_FixedArray {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_FixedArrayBase {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Foreign {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_HeapObject {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_InterceptorInfo {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_InternalizedString {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_JSArray {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_JSArrayBuffer {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_JSFinalizationRegistry {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_JSFunction {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_JSGeneratorObject {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_JSGlobalProxy {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_JSObject {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_JSPromise {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_JSReceiver {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Map {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Module {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Name {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_NameToIndexHashTable {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_NativeContext {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Object {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_ObjectBoilerplateDescription {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_ObjectHashTable {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_PreparseData {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_RegExpDataWrapper {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Script {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_SharedFunctionInfo {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Smi {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_StackTraceInfo {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_String_ {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_TrustedByteArray_f465 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_7b52 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_TurbofanType {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_ArrayList_Undefined {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_28cd {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_ByteArray_FixedArray {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Cell_Undefined {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_CoverageInfo_Undefined {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_DependentCode_Map {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_DescriptorArray_WasmStruct {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_07dd {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_7e2d {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_0049 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_42ea {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_993a {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_JSArrayBuffer_Undefined {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_bb0e {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_JSCallable {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_fc43 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_JSFunction_Smi {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_JSFunction_Undefined {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_3610 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_JSObjectOrUndefined {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_810b {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_JSPromise_Undefined {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_55dd {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_JSPrototype {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_JSReceiver_Undefined {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Name_Undefined {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Null_Weak_Map {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Object_Hole {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_3116 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_92bb {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_ScopeInfo_Undefined {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_9752 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_SharedFunctionInfo_Script {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_3d82 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_AllocationSite {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_ByteArray {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_923b {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_f77a {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_Cell {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_Code {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_CppGCManagedBase {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_c02b {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_FixedArray_Undefined {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_FixedArray {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_Foreign_Undefined {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_54d2 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_8f8e {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_0861 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_086f {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_JSAny {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_1eb5 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Number {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_MaybeObject {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_Hole {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_4598 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_JSObject {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_LoadHandler {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_3aa6 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_d500 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_PromiseReaction {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_SharedFunctionInfo {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_String__ScopeInfo {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_String_ {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_9463 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_3362 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_0f9b {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_b24f {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_Undefined {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Smi_WeakArrayList {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_SourceTextModule_TheHole {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_StackTraceInfo_TheHole {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_String__Undefined {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_6f09 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_TheHole_JSObject {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Undefined_AccessCheckInfo {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_a145 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_8eba {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Undefined_InterceptorInfo {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_Undefined_JSFunction {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_43b2 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_bd01 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_WasmCustomMapWrapper_Null {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_2772 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_WeakArrayList_Undefined {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_Union_WeakCell_Undefined {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_0392 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_WasmCustomMap {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_WasmFuncRef {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_c9c0 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_WasmModuleObject {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_WasmStackObject {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_2e87 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_39a5 {
    pub base: TaggedImpl_0_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember_WeakArrayList {
    pub base: TaggedImpl_0_u32,
}

impl TaggedMember_HeapObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl_0_u32::new() } }
}

impl TaggedMember_Map {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl_0_u32::new() } }
}

impl TaggedMember_Smi {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl_0_u32::new() } }
}

impl TaggedMember_92bb {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl_0_u32::new() } }
}

impl TaggedMember_Union_Smi_LoadHandler {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl_0_u32::new() } }
}

// Stores a BitFieldGroup<Group, uint32_t> as a Smi. The bits must fit in
// 31 bits. Torque uses SmiTagged<GroupName>, where GroupName extends uint31.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_08213 {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiBitFieldMember_DebuggerHints {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_3857d {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiBitFieldMember_Bits {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_a80bf {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_03d63 {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiBitFieldMember_Status {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiBitFieldMember_DisplayFlags {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiBitFieldMember_StyleFlags {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_1f3af {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_f9c6d {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_a8d33 {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_2f7be {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_bde10 {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_73bb8 {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_89eaa {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_38bf5 {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_538e1 {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_9889c {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_cb3ee {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_6365e {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_4070a {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_384b5 {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_bf934 {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_c4746 {
    pub base: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SmiBitFieldMember_Flags_ae3b6 {
    pub base: TaggedMember_Smi,
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct UnalignedValueMember_usize {
    pub storage_: [i8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct UnalignedValueMember_Float64 {
    pub storage_: [i8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct UnalignedValueMember_Data {
    pub storage_: [i8; 32],
}

impl UnalignedValueMember_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: usize) { Self::set_value(this, value); }
}

impl UnalignedValueMember_Float64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: Float64) { Self::set_value(this, value); }
}

impl UnalignedValueMember_usize {
    #[inline]
    pub unsafe fn value(this: *const Self) -> usize {
        ReadUnalignedValue_usize_i8_ptr(&raw const (*this).storage_ as *const i8)
    }
}

impl UnalignedValueMember_Float64 {
    #[inline]
    pub unsafe fn value(this: *const Self) -> Float64 {
        ReadUnalignedValue_Float64_i8_ptr(&raw const (*this).storage_ as *const i8)
    }
}

impl UnalignedValueMember_usize {
    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: usize) {
        WriteUnalignedValue_usize_i8_ptr(&raw mut (*this).storage_ as *mut i8, value);
    }
}

impl UnalignedValueMember_Float64 {
    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: Float64) {
        WriteUnalignedValue_Float64_i8_ptr(&raw mut (*this).storage_ as *mut i8, value);
    }
}

impl UnalignedValueMember_Data {
    #[inline]
    pub unsafe fn address_const(this: *const Self) -> *const HashSeed_Data {
        &raw const (*this).storage_ as *const HashSeed_Data
    }

    #[inline]
    pub unsafe fn address(this: *mut Self) -> *mut HashSeed_Data { &raw mut (*this).storage_ as *mut HashSeed_Data }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedDoubleMember {
    pub base: UnalignedValueMember_Float64,
}

impl UnalignedDoubleMember {
    #[inline]
    pub unsafe fn ctor_Float64(this: *mut Self, value: Float64) {
        UnalignedValueMember_Float64::ctor(this as *mut UnalignedValueMember_Float64, value);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: f64) {
        UnalignedValueMember_Float64::ctor(this as *mut UnalignedValueMember_Float64, Float64::FromMaybeNaN(value));
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> f64 {
        Float64::get_scalar(&UnalignedValueMember_Float64::value(this as *const UnalignedValueMember_Float64))
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: f64) {
        UnalignedValueMember_Float64::set_value(
            this as *mut UnalignedValueMember_Float64,
            Float64::FromMaybeNaN(value),
        );
    }

    #[inline]
    pub unsafe fn value_as_bits(this: *const Self) -> usize {
        UnalignedValueMember_Float64::value(this as *const UnalignedValueMember_Float64).get_bits()
    }

    #[inline]
    pub unsafe fn set_value_as_bits(this: *mut Self, value: usize) {
        UnalignedValueMember_Float64::set_value(this as *mut UnalignedValueMember_Float64, Float64::FromBits(value));
    }
}

// JSDispatchHandleMember stores a 32-bit JSDispatchHandle as a member of a
// HeapObject subclass. Explicit padding must be added to the containing
// class on builds with kTaggedSize == 8.
//
// Use HeapObject::AllocateAndInstallJSDispatchHandle() to install the handle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchHandleMember {
    pub storage_: atomic_u32,
}

impl JSDispatchHandleMember {
    #[inline]
    pub unsafe fn new() -> Self { Self { storage_: atomic_u32::new_u32(0) } }
}

// This helper static class represents a tagged field of type T at offset
// kFieldOffset inside some host HeapObject.
// For full-pointer mode this type adds no overhead but when pointer
// compression is enabled such class allows us to use proper decompression
// function depending on the field type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_ByteArray_92 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_Code_4_2c4d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_CodeWrapper_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_FixedArray_100 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_FixedArray_112 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_FixedArray_116 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_FixedArray_120 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_FixedArray_124 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_FixedArray_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_FixedArray_76 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_FixedArray_88 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_FixedArray_96 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_FixedUInt32Array_20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_e74b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_Map {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_Map_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_MapWord {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_NativeContext_84 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_Object_0_418d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_Object_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_Object_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_Object_20_25a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_Object_20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_Object_4_0f57 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_Object_8_e7f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_Object_80 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_d7c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_0792 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_Smi_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_Smi_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_String__12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_TrustedByteArray_6027 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_TrustedByteArray_9d67 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_5da4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_cdcb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_be00 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_7444 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_TrustedObject_0_4572 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_192d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_JSAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_5a8d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_8fb2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField_WasmInstanceObject_80 {
    pub _empty: u8,
}
