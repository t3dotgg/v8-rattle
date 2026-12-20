// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/contexts-inl.h, src/objects/contexts.cc, src/objects/contexts.h

use crate::instance_types;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::stdout;
use crate::include::v8_internal::kHeapObjectTag;
use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5, v8_Nothing_135_f3b17};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr_atomic_d82f7, __atomic_base_i32_0};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_release};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::opaque::HeapObjectSizeTag;
use crate::src::ast::modules::SourceTextModuleDescriptor;
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, AllocationType, InitializationFlag, IsImmutableLexicalOrPrivateVariableMode,
    MaybeAssignedFlag, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, USE_DEFAULT_MINIMUM_CAPACITY, VariableMode,
    allocation_type, is_sloppy, kAcquireLoad, kCppHeapPointerSlotSize, kCreatedInitialized, kNeedsInitialization,
    kRelaxedLoad, kRelaxedStore, kReleaseStore, kTaggedSize, language_mode, variable_mode,
};
use crate::src::copies::lib::__math::traits::signbit_void_f64;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{
    DirectHandle, Handle, Is_ContextCell_Object, handle_Object, handle_Smi,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3, internal_handle_T_Isolate_ptr_72_3c72b,
    internal_handle_T_Isolate_ptr_72_a2e4f,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, Cast_Object_Object_Tagged, Cast_Smi_Object_Tagged, Is_HeapNumber_Object,
    Is_NativeContext, Is_Smi_Object, internal_Cast_T_SourceLocation_520_31341,
    internal_Cast_T_SourceLocation_520_7b03b, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_Cast_Tagged_Object_SourceLocation_520_4a3b5,
    internal_Cast_Tagged_Object_SourceLocation_520_b46eb, internal_Is_T_202_e5513,
    internal_UncheckedCast_Tagged_Object_244_56155,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::elements_kind::{ElementsKind, FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND, IsFastElementsKind};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_442b, kDefaultMode};
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray};
use crate::src::objects::function_kind::{
    FunctionKind, IsAsyncFunction, IsClassConstructor, IsFunctionWithoutPrototype, IsGeneratorFunction,
    IsModuleWithTopLevelAwait,
};
use crate::src::objects::hash_table::{EphemeronHashTable, HashTable, NameToIndexHashTable, NameToIndexShape};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsContext, IsEphemeronHashTable, IsHeapNumber, IsJSContextExtensionObject_Tagged_HeapObject,
    IsJSReceiver, IsNativeContext_Tagged_HeapObject, op_eq,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{
    IsTdzHole, IsTheHole_Tagged_HeapObject, IsUndefined, IsUndefinedContextCell, IsUndefined_Tagged_HeapObject,
};
use crate::src::objects::ordered_hash_table::OrderedHashSet;
use crate::src::objects::property_details::{ABSENT, NONE, PropertyAttributes, READ_ONLY};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::{
    ScopeInfo, ScopeInfo_LocalNamesRange, ScopeInfo_LocalNamesRange_Iterator_, VariableLookupResult, op_ne,
};
use crate::src::objects::slots::MemsetTagged_T;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String_;
use crate::src::objects::string_set::StringSet;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi, Tagged_Union_Smi_Undefined,
    Tagged_Union_Undefined_FixedDoubleArray, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    TaggedMember_Context, TaggedMember_DependentCode, TaggedMember_JSAny, TaggedMember_NameToIndexHashTable,
    TaggedMember_Object, TaggedMember_Smi, UnalignedDoubleMember,
};
use crate::src::objects::tagged_impl::ShortPrint__IO_FILE_ptr;
use crate::src::objects::templates::ObjectTemplateInfo;
use crate::src::objects::union::{JSAny, Union_JSObject_bc8a, internal_Union_e13b5};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, root_index};
use crate::src::sandbox::cppheap_pointer_tag::kMicrotaskQueueTag;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::utils::utils::PrintF;
use rt::offset_of;

impl ScriptContextTable {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn length(this: *const Self, p1: AcquireLoadTag) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(AsAtomicImpl::<i32>::Acquire_Load_const_u32(
            &raw const (*this).length_,
        ))
    }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32, p2: ReleaseStoreTag) {
        AsAtomicImpl::<i32>::Release_Store_u32(&raw mut (*this).length_, value);
    }

    #[inline]
    pub unsafe fn names_to_context_index(
        this: *const Self,
    ) -> internal_Tagged_c3d49<NameToIndexHashTable, Tagged_HeapObject> {
        (*this).names_to_context_index_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_names_to_context_index(
        this: *mut Self,
        value: internal_Tagged_c3d49<NameToIndexHashTable, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_NameToIndexHashTable::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).names_to_context_index_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn get(this: *const Self, i: u32) -> internal_Tagged_c3d49<Context, Tagged_HeapObject> {
        TaggedArrayBase_442b::internal_get_u32_const_6bb79(this as *const TaggedArrayBase_442b, i)
    }

    #[inline]
    pub unsafe fn get_AcquireLoadTag(
        this: *const Self,
        i: u32,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Context, Tagged_HeapObject> {
        TaggedArrayBase_442b::internal_get_u32_AcquireLoadTag_const_7cef6(this as *const TaggedArrayBase_442b, i, tag)
    }
}

impl Context {
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        Self::SizeFor(Self::length_RelaxedLoadTag(this, kRelaxedLoad))
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(&raw mut (*this).length_, Smi::FromInt(value));
    }

    #[inline]
    pub unsafe fn length_RelaxedLoadTag(this: *const Self, p1: RelaxedLoadTag) -> i32 {
        TaggedMember_Smi::internal_Relaxed_Load_const_d857f(&raw const (*this).length_).value()
    }

    #[inline(always)]
    pub unsafe fn IsElementTdzHole(this: *mut Self, index: i32) -> bool {
        let value = Self::get_RelaxedLoadTag(this, index, kRelaxedLoad);
        IsTdzHole(value)
    }

    #[inline(always)]
    pub unsafe fn GetNoCell_AcquireLoadTag(this: *mut Self, index: i32, tag: AcquireLoadTag) -> Tagged_Object {
        let value = Self::get(this, index, tag);
        value
    }

    #[inline(always)]
    pub unsafe fn GetNoCell_RelaxedLoadTag(this: *mut Self, index: i32, tag: RelaxedLoadTag) -> Tagged_Object {
        let value = Self::get_RelaxedLoadTag(this, index, tag);
        value
    }

    #[inline(always)]
    pub unsafe fn GetNoCell(this: *mut Self, index: i32) -> Tagged_Object {
        Self::GetNoCell_RelaxedLoadTag(this, index, kRelaxedLoad)
    }

    #[inline(always)]
    pub unsafe fn SetNoCell_RelaxedStoreTag(
        this: *mut Self,
        index: i32,
        value: Tagged_Object,
        tag: RelaxedStoreTag,
        mode: WriteBarrierMode,
    ) {
        Self::set_RelaxedStoreTag(this, index, value, mode, tag);
    }

    #[inline(always)]
    pub unsafe fn SetNoCell_ReleaseStoreTag(
        this: *mut Self,
        index: i32,
        value: Tagged_Object,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        Self::set_ReleaseStoreTag(this, index, value, mode, tag);
    }

    #[inline(always)]
    pub unsafe fn SetNoCell(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::SetNoCell_RelaxedStoreTag(this, index, value, kRelaxedStore, mode);
    }

    /// Setter and getter for elements (relaxed / acquire-release variants).
    #[inline(always)]
    pub unsafe fn get_RelaxedLoadTag(this: *const Self, index: i32, p2: RelaxedLoadTag) -> Tagged_Object {
        TaggedMember_Object::internal_Relaxed_Load_const_40312(
            (Self::elements_const(this) as *const TaggedMember_Object).offset(index as isize),
        )
    }

    #[inline(always)]
    pub unsafe fn get(this: *const Self, index: i32, p2: AcquireLoadTag) -> Tagged_Object {
        TaggedMember_Object::internal_Acquire_Load_const_917a3(
            (Self::elements_const(this) as *const TaggedMember_Object).offset(index as isize),
        )
    }

    #[inline(always)]
    pub unsafe fn set(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::set_RelaxedStoreTag(this, index, value, mode, kRelaxedStore);
    }

    #[inline(always)]
    pub unsafe fn set_RelaxedStoreTag(
        this: *mut Self,
        index: i32,
        value: Tagged_Object,
        mode: WriteBarrierMode,
        p4: RelaxedStoreTag,
    ) {
        TaggedMember_Object::Relaxed_Store_Tagged_Object(
            (Self::elements(this) as *mut TaggedMember_Object).offset(index as isize),
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline(always)]
    pub unsafe fn set_ReleaseStoreTag(
        this: *mut Self,
        index: i32,
        value: Tagged_Object,
        mode: WriteBarrierMode,
        p4: ReleaseStoreTag,
    ) {
        TaggedMember_Object::Release_Store_Tagged_Object(
            (Self::elements(this) as *mut TaggedMember_Object).offset(index as isize),
            this as *mut HeapObject,
            value,
            mode,
        );
    }
}

impl NativeContext {
    #[inline(always)]
    pub unsafe fn set(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode, tag: ReleaseStoreTag) {
        Context::set_ReleaseStoreTag(this as *mut Context, index, value, mode, tag);
    }
}

impl Context {
    /// Direct slot access.
    #[inline]
    pub unsafe fn scope_info(this: *const Self) -> internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
            (*(Self::elements_const(this) as *const TaggedMember_Object).offset(Self::SCOPE_INFO_INDEX as isize))
                .internal_load_const_8fdac(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Direct slot access.
    #[inline]
    pub unsafe fn set_scope_info(
        this: *mut Self,
        value: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Object::store_Tagged_Object(
            (Self::elements(this) as *mut TaggedMember_Object).offset(Self::SCOPE_INFO_INDEX as isize),
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn unchecked_previous(this: *const Self) -> Tagged_Object {
        Self::get_RelaxedLoadTag(this, Self::PREVIOUS_INDEX as i32, kRelaxedLoad)
    }

    #[inline]
    pub unsafe fn previous(this: *const Self) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        let result = Self::get_RelaxedLoadTag(this, Self::PREVIOUS_INDEX as i32, kRelaxedLoad);
        internal_UncheckedCast_Tagged_Object_244_56155::<Self>(result)
    }

    #[inline]
    pub unsafe fn set_previous(
        this: *mut Self,
        context: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        Self::set(this, Self::PREVIOUS_INDEX as i32, Tagged_Object::new_TaggedImpl_1_usize(context.base.base), mode);
    }

    #[inline]
    pub unsafe fn next_context_link(this: *const Self) -> Tagged_Object {
        Self::get_RelaxedLoadTag(this, Self::NEXT_CONTEXT_LINK as i32, kRelaxedLoad)
    }

    #[inline]
    pub unsafe fn set_next_context_link(this: *mut Self, object: Tagged_Object, mode: WriteBarrierMode) {
        Self::set(this, Self::NEXT_CONTEXT_LINK as i32, object, mode);
    }

    #[inline]
    pub unsafe fn has_extension(this: *const Self) -> bool {
        ScopeInfo::HasContextExtensionSlot(Self::scope_info(this).op_arrow())
            && !IsUndefined_Tagged_HeapObject(Self::extension(this))
    }

    #[inline]
    pub unsafe fn extension(this: *const Self) -> Tagged_HeapObject {
        Cast_HeapObject_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::EXTENSION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Compute the native context.
    #[inline]
    pub unsafe fn native_context(this: *const Self) -> internal_Tagged_c3d49<NativeContext, Tagged_HeapObject> {
        Map::native_context(HeapObject::map(this as *const HeapObject).op_arrow())
    }

    #[inline]
    pub unsafe fn global_object(this: *const Self) -> internal_Tagged_c3d49<JSGlobalObject, Tagged_HeapObject> {
        NativeContext::global_object(Self::native_context(this).op_arrow())
    }

    #[inline]
    pub unsafe fn global_proxy(this: *const Self) -> internal_Tagged_c3d49<JSGlobalProxy, Tagged_HeapObject> {
        NativeContext::global_proxy(Self::native_context(this).op_arrow())
    }

    /// Predicates for context types.  IsNativeContext is already defined on
    /// Object.
    #[inline]
    pub unsafe fn IsFunctionContext(this: *const Self) -> bool {
        Map::instance_type(HeapObject::map(this as *const HeapObject).op_arrow())
            == instance_types::FUNCTION_CONTEXT_TYPE
    }

    #[inline]
    pub unsafe fn IsCatchContext(this: *const Self) -> bool {
        Map::instance_type(HeapObject::map(this as *const HeapObject).op_arrow()) == instance_types::CATCH_CONTEXT_TYPE
    }

    #[inline]
    pub unsafe fn IsWithContext(this: *const Self) -> bool {
        Map::instance_type(HeapObject::map(this as *const HeapObject).op_arrow()) == instance_types::WITH_CONTEXT_TYPE
    }

    #[inline]
    pub unsafe fn IsDebugEvaluateContext(this: *const Self) -> bool {
        Map::instance_type(HeapObject::map(this as *const HeapObject).op_arrow())
            == instance_types::DEBUG_EVALUATE_CONTEXT_TYPE
    }

    #[inline]
    pub unsafe fn IsBlockContext(this: *const Self) -> bool {
        Map::instance_type(HeapObject::map(this as *const HeapObject).op_arrow()) == instance_types::BLOCK_CONTEXT_TYPE
    }

    #[inline]
    pub unsafe fn IsModuleContext(this: *const Self) -> bool {
        Map::instance_type(HeapObject::map(this as *const HeapObject).op_arrow()) == instance_types::MODULE_CONTEXT_TYPE
    }

    #[inline]
    pub unsafe fn IsEvalContext(this: *const Self) -> bool {
        Map::instance_type(HeapObject::map(this as *const HeapObject).op_arrow()) == instance_types::EVAL_CONTEXT_TYPE
    }

    #[inline]
    pub unsafe fn IsScriptContext(this: *const Self) -> bool {
        Map::instance_type(HeapObject::map(this as *const HeapObject).op_arrow()) == instance_types::SCRIPT_CONTEXT_TYPE
    }

    #[inline]
    pub unsafe fn HasContextCells(this: *const Self) -> bool {
        ScopeInfo::HasContextCells(Self::scope_info(this).op_arrow())
    }

    #[inline]
    pub unsafe fn abstract_module_source_function(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::ABSTRACT_MODULE_SOURCE_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn abstract_module_source_prototype(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::ABSTRACT_MODULE_SOURCE_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn accessor_property_descriptor_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::ACCESSOR_PROPERTY_DESCRIPTOR_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn aggregate_error_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::AGGREGATE_ERROR_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn allow_code_gen_from_strings(this: *const Self) -> Tagged_Object {
        Cast_Object_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::ALLOW_CODE_GEN_FROM_STRINGS_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn array_buffer_fun(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::ARRAY_BUFFER_FUN_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn array_entries_iterator(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::ARRAY_ENTRIES_ITERATOR_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn array_for_each_iterator(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::ARRAY_FOR_EACH_ITERATOR_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn array_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::ARRAY_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn array_function_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get(this, Self::ARRAY_FUNCTION_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn array_keys_iterator(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::ARRAY_KEYS_ITERATOR_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn array_values_iterator(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::ARRAY_VALUES_ITERATOR_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn async_from_sync_iterator_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::ASYNC_FROM_SYNC_ITERATOR_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn async_function_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::ASYNC_FUNCTION_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn async_function_object_map(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::ASYNC_FUNCTION_OBJECT_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn async_function_with_name_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::ASYNC_FUNCTION_WITH_NAME_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn async_generator_function_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::ASYNC_GENERATOR_FUNCTION_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn async_generator_function_with_name_map(
        this: *const Self,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::ASYNC_GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn async_generator_object_prototype_map(
        this: *const Self,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::ASYNC_GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn async_module_evaluate_internal(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::ASYNC_MODULE_EVALUATE_INTERNAL as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn atomics_waitasync_promises(
        this: *const Self,
    ) -> internal_Tagged_c3d49<OrderedHashSet, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<OrderedHashSet>(
            Self::get_RelaxedLoadTag(this, Self::ATOMICS_WAITASYNC_PROMISES as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn bigint_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::BIGINT_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn bigint_function_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get(this, Self::BIGINT_FUNCTION_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn block_context_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::BLOCK_CONTEXT_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn block_context_map_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::BLOCK_CONTEXT_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn boolean_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::BOOLEAN_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn boolean_function_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get(this, Self::BOOLEAN_FUNCTION_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn bound_function_with_constructor_map(
        this: *const Self,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::BOUND_FUNCTION_WITH_CONSTRUCTOR_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn bound_function_with_constructor_map_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::BOUND_FUNCTION_WITH_CONSTRUCTOR_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn bound_function_without_constructor_map(
        this: *const Self,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::BOUND_FUNCTION_WITHOUT_CONSTRUCTOR_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn bound_function_without_constructor_map_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::BOUND_FUNCTION_WITHOUT_CONSTRUCTOR_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn callsite_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::CALLSITE_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn catch_context_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::CATCH_CONTEXT_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn catch_context_map_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::CATCH_CONTEXT_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn class_function_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::CLASS_FUNCTION_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn context_extension_function(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::CONTEXT_EXTENSION_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn data_property_descriptor_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::DATA_PROPERTY_DESCRIPTOR_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn data_view_fun(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::DATA_VIEW_FUN_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn date_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::DATE_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn debug_context_id(this: *const Self) -> Tagged_Union_Smi_Undefined {
        internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<internal_Union_e13b5<Smi, Undefined>>(
            Self::get_RelaxedLoadTag(this, Self::DEBUG_CONTEXT_ID_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn debug_evaluate_context_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::DEBUG_EVALUATE_CONTEXT_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn embedder_data(this: *const Self) -> Tagged_HeapObject {
        Cast_HeapObject_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::EMBEDDER_DATA_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn empty_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::EMPTY_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn error_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::ERROR_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn error_message_for_code_gen_from_strings(this: *const Self) -> Tagged_Object {
        Cast_Object_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::ERROR_MESSAGE_FOR_CODE_GEN_FROM_STRINGS_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn error_message_for_wasm_code_gen(this: *const Self) -> Tagged_Object {
        Cast_Object_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::ERROR_MESSAGE_FOR_WASM_CODE_GEN_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn error_to_string(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::ERROR_TO_STRING as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn errors_thrown(this: *const Self) -> Tagged_Smi {
        Cast_Smi_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::ERRORS_THROWN_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn eval_context_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::EVAL_CONTEXT_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn eval_context_map_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::EVAL_CONTEXT_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn eval_error_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::EVAL_ERROR_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn extras_binding_object(this: *const Self) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::EXTRAS_BINDING_OBJECT_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn fast_aliased_arguments_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::FAST_ALIASED_ARGUMENTS_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn fast_aliased_arguments_map_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::FAST_ALIASED_ARGUMENTS_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn fast_template_instantiations_cache(
        this: *const Self,
    ) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
            Self::get_RelaxedLoadTag(this, Self::FAST_TEMPLATE_INSTANTIATIONS_CACHE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn function_context_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::FUNCTION_CONTEXT_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn function_context_map_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::FUNCTION_CONTEXT_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn function_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::FUNCTION_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn function_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::FUNCTION_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn function_prototype(this: *const Self) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::FUNCTION_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn function_prototype_apply(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::FUNCTION_PROTOTYPE_APPLY_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn function_prototype_apply_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get(this, Self::FUNCTION_PROTOTYPE_APPLY_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn function_to_string(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::FUNCTION_TO_STRING_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn function_with_name_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::FUNCTION_WITH_NAME_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn function_with_readonly_prototype_map(
        this: *const Self,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::FUNCTION_WITH_READONLY_PROTOTYPE_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn function_without_prototype_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn generator_function_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::GENERATOR_FUNCTION_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn generator_function_with_name_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn generator_next_internal(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::GENERATOR_NEXT_INTERNAL as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn generator_object_prototype_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn global_eval_fun(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::GLOBAL_EVAL_FUN_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn global_parse_float_fun(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::GLOBAL_PARSE_FLOAT_FUN_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn global_parse_int_fun(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::GLOBAL_PARSE_INT_FUN_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn global_proxy_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::GLOBAL_PROXY_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn global_proxy_object(this: *const Self) -> internal_Tagged_c3d49<JSGlobalProxy, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSGlobalProxy>(
            Self::get_RelaxedLoadTag(this, Self::GLOBAL_PROXY_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn global_proxy_object_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSGlobalProxy, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSGlobalProxy>(
            Self::get(this, Self::GLOBAL_PROXY_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_array_iterator_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::INITIAL_ARRAY_ITERATOR_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_array_iterator_map_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::INITIAL_ARRAY_ITERATOR_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_array_iterator_prototype(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::INITIAL_ARRAY_ITERATOR_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_array_prototype(this: *const Self) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::INITIAL_ARRAY_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_array_prototype_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get(this, Self::INITIAL_ARRAY_PROTOTYPE_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_async_generator_prototype(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::INITIAL_ASYNC_GENERATOR_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_async_iterator_prototype(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::INITIAL_ASYNC_ITERATOR_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_error_prototype(this: *const Self) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::INITIAL_ERROR_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_generator_prototype(this: *const Self) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::INITIAL_GENERATOR_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_iterator_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::INITIAL_ITERATOR_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_iterator_helper_prototype(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::INITIAL_ITERATOR_HELPER_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_iterator_prototype(this: *const Self) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::INITIAL_ITERATOR_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_map_iterator_prototype(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::INITIAL_MAP_ITERATOR_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_object_prototype(this: *const Self) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::INITIAL_OBJECT_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_object_prototype_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get(this, Self::INITIAL_OBJECT_PROTOTYPE_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_set_iterator_prototype(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::INITIAL_SET_ITERATOR_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_string_iterator_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::INITIAL_STRING_ITERATOR_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_string_iterator_map_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::INITIAL_STRING_ITERATOR_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn initial_string_prototype(this: *const Self) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::INITIAL_STRING_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn intl_collator_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::INTL_COLLATOR_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn intl_date_time_format_function(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::INTL_DATE_TIME_FORMAT_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn intl_duration_format_function(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::INTL_DURATION_FORMAT_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn intl_locale_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::INTL_LOCALE_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn intl_number_format_function(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::INTL_NUMBER_FORMAT_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn intl_segment_data_object_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::INTL_SEGMENT_DATA_OBJECT_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn intl_segment_data_object_wordlike_map(
        this: *const Self,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::INTL_SEGMENT_DATA_OBJECT_WORDLIKE_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn intl_segment_iterator_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::INTL_SEGMENT_ITERATOR_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn intl_segments_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::INTL_SEGMENTS_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn is_initial_array_prototype(
        this: *const Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) -> bool {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::INITIAL_ARRAY_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
        .base
        .base
        .op_eq::<1>(value.base.base)
    }

    #[inline]
    pub unsafe fn is_js_array_template_literal_object_map(
        this: *const Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> bool {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::JS_ARRAY_TEMPLATE_LITERAL_OBJECT_MAP as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
        .base
        .base
        .op_eq::<1>(value.base.base)
    }

    #[inline]
    pub unsafe fn is_wasm_js_installed(this: *const Self) -> Tagged_Smi {
        Cast_Smi_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::IS_WASM_JS_INSTALLED_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn is_wasm_jspi_installed(this: *const Self) -> Tagged_Smi {
        Cast_Smi_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::IS_WASM_JSPI_INSTALLED_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn iterator_result_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::ITERATOR_RESULT_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn iterator_result_map_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::ITERATOR_RESULT_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_array_holey_double_elements_map(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::JS_ARRAY_HOLEY_DOUBLE_ELEMENTS_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_array_holey_elements_map(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::JS_ARRAY_HOLEY_ELEMENTS_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_array_holey_smi_elements_map(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::JS_ARRAY_HOLEY_SMI_ELEMENTS_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_array_packed_double_elements_map(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::JS_ARRAY_PACKED_DOUBLE_ELEMENTS_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_array_packed_elements_map(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::JS_ARRAY_PACKED_ELEMENTS_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_array_packed_smi_elements_map(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::JS_ARRAY_PACKED_SMI_ELEMENTS_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_array_template_literal_object_map(
        this: *const Self,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::JS_ARRAY_TEMPLATE_LITERAL_OBJECT_MAP as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_deferred_module_namespace_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::JS_DEFERRED_MODULE_NAMESPACE_MAP as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_disposable_stack_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::JS_DISPOSABLE_STACK_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_map_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::JS_MAP_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_module_namespace_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::JS_MODULE_NAMESPACE_MAP as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_rab_gsab_data_view_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::JS_RAB_GSAB_DATA_VIEW_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_raw_json_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::JS_RAW_JSON_MAP as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_set_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::JS_SET_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn js_weak_map_fun(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::JS_WEAK_MAP_FUN_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn map_cache(this: *const Self) -> Tagged_Object {
        Cast_Object_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::MAP_CACHE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn map_delete(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::MAP_DELETE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn map_get(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::MAP_GET_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn map_has(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::MAP_HAS_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn map_key_iterator_map(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::MAP_KEY_ITERATOR_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn map_key_value_iterator_map(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::MAP_KEY_VALUE_ITERATOR_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn map_set(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::MAP_SET_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn map_value_iterator_map(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::MAP_VALUE_ITERATOR_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn math_random_cache(this: *const Self) -> Tagged_Union_Undefined_FixedDoubleArray {
        internal_Cast_Tagged_Object_SourceLocation_520_b46eb::<internal_Union_e13b5<Undefined, FixedDoubleArray>>(
            Self::get_RelaxedLoadTag(this, Self::MATH_RANDOM_CACHE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn math_random_state(this: *const Self) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<ByteArray>(
            Self::get_RelaxedLoadTag(this, Self::MATH_RANDOM_STATE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn meta_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::META_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn meta_map_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::META_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn module_context_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::MODULE_CONTEXT_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn normalized_map_cache(this: *const Self) -> Tagged_Object {
        Cast_Object_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::NORMALIZED_MAP_CACHE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn number_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::NUMBER_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn number_function_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get(this, Self::NUMBER_FUNCTION_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn object_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::OBJECT_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn object_function_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get(this, Self::OBJECT_FUNCTION_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn object_function_prototype(this: *const Self) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::OBJECT_FUNCTION_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn object_function_prototype_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::OBJECT_FUNCTION_PROTOTYPE_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn object_to_string(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::OBJECT_TO_STRING as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn object_value_of_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::OBJECT_VALUE_OF_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn perform_promise_then(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::PERFORM_PROMISE_THEN_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn promise_all(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::PROMISE_ALL_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn promise_all_settled(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::PROMISE_ALL_SETTLED_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn promise_any(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::PROMISE_ANY_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn promise_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::PROMISE_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn promise_function_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get(this, Self::PROMISE_FUNCTION_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn promise_prototype(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get(this, Self::PROMISE_PROTOTYPE_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn promise_resolve(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::PROMISE_RESOLVE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn promise_then(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::PROMISE_THEN_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn promise_then_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get(this, Self::PROMISE_THEN_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn proxy_callable_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::PROXY_CALLABLE_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn proxy_constructor_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::PROXY_CONSTRUCTOR_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn proxy_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::PROXY_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn range_error_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::RANGE_ERROR_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn recorder_context_id(this: *const Self) -> Tagged_Object {
        Cast_Object_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::RECORDER_CONTEXT_ID as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn reference_error_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::REFERENCE_ERROR_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn regexp_exec_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::REGEXP_EXEC_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn regexp_exec_function_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get(this, Self::REGEXP_EXEC_FUNCTION_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn regexp_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::REGEXP_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn regexp_function_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get(this, Self::REGEXP_FUNCTION_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn regexp_last_match_info(
        this: *const Self,
    ) -> internal_Tagged_c3d49<RegExpMatchInfo, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<RegExpMatchInfo>(
            Self::get_RelaxedLoadTag(this, Self::REGEXP_LAST_MATCH_INFO_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn regexp_prototype_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::REGEXP_PROTOTYPE_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn regexp_result_indices_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::REGEXP_RESULT_INDICES_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn retained_maps(this: *const Self) -> Tagged_Object {
        Cast_Object_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::RETAINED_MAPS as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn script_context_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::SCRIPT_CONTEXT_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn script_context_table(
        this: *const Self,
    ) -> internal_Tagged_c3d49<ScriptContextTable, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScriptContextTable>(
            Self::get_RelaxedLoadTag(this, Self::SCRIPT_CONTEXT_TABLE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn script_context_table_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<ScriptContextTable, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScriptContextTable>(
            Self::get(this, Self::SCRIPT_CONTEXT_TABLE_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn script_execution_callback(this: *const Self) -> Tagged_Object {
        Cast_Object_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::SCRIPT_EXECUTION_CALLBACK_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn security_token(this: *const Self) -> Tagged_Object {
        Cast_Object_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::SECURITY_TOKEN_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn serialized_objects(this: *const Self) -> Tagged_HeapObject {
        Cast_HeapObject_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::SERIALIZED_OBJECTS as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_abstract_module_source_function(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ABSTRACT_MODULE_SOURCE_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_abstract_module_source_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ABSTRACT_MODULE_SOURCE_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_accessor_property_descriptor_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ACCESSOR_PROPERTY_DESCRIPTOR_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_add(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::SET_ADD_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_allow_code_gen_from_strings(this: *mut Self, value: Tagged_Object) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ALLOW_CODE_GEN_FROM_STRINGS_INDEX as i32,
            value,
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_array_buffer_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ARRAY_BUFFER_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_array_buffer_noinit_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ARRAY_BUFFER_NOINIT_FUN_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_array_entries_iterator(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ARRAY_ENTRIES_ITERATOR_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_array_for_each_iterator(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ARRAY_FOR_EACH_ITERATOR_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_array_join_stack(this: *mut Self, value: Tagged_HeapObject) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ARRAY_JOIN_STACK_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_array_keys_iterator(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ARRAY_KEYS_ITERATOR_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_array_values_iterator(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ARRAY_VALUES_ITERATOR_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_async_from_sync_iterator_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ASYNC_FROM_SYNC_ITERATOR_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_async_function_constructor(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ASYNC_FUNCTION_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_async_function_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ASYNC_FUNCTION_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_async_function_object_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ASYNC_FUNCTION_OBJECT_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_async_function_with_name_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ASYNC_FUNCTION_WITH_NAME_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_async_generator_function_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ASYNC_GENERATOR_FUNCTION_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_async_generator_function_with_name_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ASYNC_GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_async_generator_object_prototype_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ASYNC_GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_async_module_evaluate_internal(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ASYNC_MODULE_EVALUATE_INTERNAL as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_atomics_waitasync_promises(
        this: *mut Self,
        value: internal_Tagged_c3d49<OrderedHashSet, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ATOMICS_WAITASYNC_PROMISES as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_await_context_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::AWAIT_CONTEXT_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_block_context_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::BLOCK_CONTEXT_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_bound_function_with_constructor_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::BOUND_FUNCTION_WITH_CONSTRUCTOR_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_bound_function_without_constructor_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::BOUND_FUNCTION_WITHOUT_CONSTRUCTOR_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_call_as_constructor_delegate(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::CALL_AS_CONSTRUCTOR_DELEGATE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_call_as_function_delegate(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::CALL_AS_FUNCTION_DELEGATE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_callsite_function(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::CALLSITE_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_catch_context_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::CATCH_CONTEXT_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_class_function_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::CLASS_FUNCTION_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_context_extension_function(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::CONTEXT_EXTENSION_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_data_property_descriptor_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::DATA_PROPERTY_DESCRIPTOR_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_debug_context_id(this: *mut Self, value: Tagged_Union_Smi_Undefined) {
        Self::set_ReleaseStoreTag(
            this,
            Self::DEBUG_CONTEXT_ID_INDEX as i32,
            value.base,
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_debug_evaluate_context_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::DEBUG_EVALUATE_CONTEXT_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_delete(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::SET_DELETE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_embedder_data(this: *mut Self, value: Tagged_HeapObject) {
        Self::set_ReleaseStoreTag(
            this,
            Self::EMBEDDER_DATA_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_empty_function(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::EMPTY_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_error_message_for_code_gen_from_strings(this: *mut Self, value: Tagged_Object) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ERROR_MESSAGE_FOR_CODE_GEN_FROM_STRINGS_INDEX as i32,
            value,
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_error_message_for_wasm_code_gen(this: *mut Self, value: Tagged_Object) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ERROR_MESSAGE_FOR_WASM_CODE_GEN_INDEX as i32,
            value,
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_error_to_string(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ERROR_TO_STRING as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_errors_thrown(this: *mut Self, value: Tagged_Smi) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ERRORS_THROWN_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_eval_context_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::EVAL_CONTEXT_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_extras_binding_object(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::EXTRAS_BINDING_OBJECT_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_fast_aliased_arguments_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::FAST_ALIASED_ARGUMENTS_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_fast_template_instantiations_cache(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::FAST_TEMPLATE_INSTANTIATIONS_CACHE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_function_context_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::FUNCTION_CONTEXT_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_function_has_instance(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::FUNCTION_HAS_INSTANCE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_function_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::FUNCTION_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_function_prototype(this: *mut Self, value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::FUNCTION_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_function_prototype_apply(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::FUNCTION_PROTOTYPE_APPLY_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_function_to_string(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::FUNCTION_TO_STRING_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_function_with_name_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::FUNCTION_WITH_NAME_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_function_with_readonly_prototype_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::FUNCTION_WITH_READONLY_PROTOTYPE_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_function_without_prototype_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_generator_function_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::GENERATOR_FUNCTION_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_generator_function_with_name_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_generator_next_internal(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::GENERATOR_NEXT_INTERNAL as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_generator_object_prototype_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_global_eval_fun(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::GLOBAL_EVAL_FUN_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_global_parse_float_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::GLOBAL_PARSE_FLOAT_FUN_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_global_parse_int_fun(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::GLOBAL_PARSE_INT_FUN_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_global_proxy_function(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::GLOBAL_PROXY_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_global_proxy_object(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSGlobalProxy, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::GLOBAL_PROXY_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_has(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::SET_HAS_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_initial_array_iterator_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_ARRAY_ITERATOR_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_array_iterator_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_ARRAY_ITERATOR_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_array_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_ARRAY_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_array_prototype_validity_cell(
        this: *mut Self,
        value: internal_Tagged_c3d49<Cell, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_ARRAY_PROTOTYPE_VALIDITY_CELL_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_async_generator_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_ASYNC_GENERATOR_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_async_iterator_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_ASYNC_ITERATOR_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_error_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_ERROR_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_generator_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_GENERATOR_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_iterator_function(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_ITERATOR_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_iterator_helper_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_ITERATOR_HELPER_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_iterator_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_ITERATOR_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_map_iterator_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_MAP_ITERATOR_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_map_prototype_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_MAP_PROTOTYPE_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_object_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_OBJECT_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_regexp_string_iterator_prototype_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_REGEXP_STRING_ITERATOR_PROTOTYPE_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_set_iterator_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_SET_ITERATOR_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_set_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_SET_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_set_prototype_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_SET_PROTOTYPE_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_string_iterator_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_STRING_ITERATOR_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_string_iterator_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_STRING_ITERATOR_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_string_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_STRING_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_weakmap_prototype_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_WEAKMAP_PROTOTYPE_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_initial_weakset_prototype_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INITIAL_WEAKSET_PROTOTYPE_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_intl_segment_data_object_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INTL_SEGMENT_DATA_OBJECT_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_intl_segment_data_object_wordlike_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INTL_SEGMENT_DATA_OBJECT_WORDLIKE_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_intl_segment_iterator_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INTL_SEGMENT_ITERATOR_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_intl_segments_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::INTL_SEGMENTS_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_is_wasm_js_installed(this: *mut Self, value: Tagged_Smi) {
        Self::set_ReleaseStoreTag(
            this,
            Self::IS_WASM_JS_INSTALLED_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_is_wasm_jspi_installed(this: *mut Self, value: Tagged_Smi) {
        Self::set_ReleaseStoreTag(
            this,
            Self::IS_WASM_JSPI_INSTALLED_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_concat_helper_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ITERATOR_CONCAT_HELPER_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_drop_helper_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ITERATOR_DROP_HELPER_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_filter_helper_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ITERATOR_FILTER_HELPER_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_flatMap_helper_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ITERATOR_FLAT_MAP_HELPER_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_map_helper_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ITERATOR_MAP_HELPER_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_result_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ITERATOR_RESULT_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_take_helper_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ITERATOR_TAKE_HELPER_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_zip_helper_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ITERATOR_ZIP_HELPER_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_iterator_zip_keyed_helper_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::ITERATOR_ZIP_KEYED_HELPER_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_js_array_template_literal_object_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::JS_ARRAY_TEMPLATE_LITERAL_OBJECT_MAP as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_js_deferred_module_namespace_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::JS_DEFERRED_MODULE_NAMESPACE_MAP as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_js_disposable_stack_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::JS_DISPOSABLE_STACK_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_js_map_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::JS_MAP_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_js_module_namespace_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::JS_MODULE_NAMESPACE_MAP as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_js_rab_gsab_data_view_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::JS_RAB_GSAB_DATA_VIEW_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_js_raw_json_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::JS_RAW_JSON_MAP as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_js_set_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::JS_SET_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_json_object(this: *mut Self, value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::JSON_OBJECT as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_key_value_iterator_map(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::SET_KEY_VALUE_ITERATOR_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_map_cache(this: *mut Self, value: Tagged_Object) {
        Self::set_ReleaseStoreTag(this, Self::MAP_CACHE_INDEX as i32, value, UPDATE_WRITE_BARRIER, kReleaseStore);
    }

    #[inline]
    pub unsafe fn set_map_delete(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::MAP_DELETE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_map_get(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::MAP_GET_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_map_has(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::MAP_HAS_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_map_key_iterator_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::MAP_KEY_ITERATOR_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_map_key_value_iterator_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::MAP_KEY_VALUE_ITERATOR_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_map_set(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::MAP_SET_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_map_value_iterator_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::MAP_VALUE_ITERATOR_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_math_random_cache(this: *mut Self, value: Tagged_Union_Undefined_FixedDoubleArray) {
        Self::set_ReleaseStoreTag(
            this,
            Self::MATH_RANDOM_CACHE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_math_random_index(this: *mut Self, value: Tagged_Smi) {
        Self::set_ReleaseStoreTag(
            this,
            Self::MATH_RANDOM_INDEX_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_math_random_state(this: *mut Self, value: internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::MATH_RANDOM_STATE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_meta_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::META_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_method_with_name_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::METHOD_WITH_NAME_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_module_context_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::MODULE_CONTEXT_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_normalized_map_cache(this: *mut Self, value: Tagged_Object) {
        Self::set_ReleaseStoreTag(
            this,
            Self::NORMALIZED_MAP_CACHE_INDEX as i32,
            value,
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_object_function(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::OBJECT_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_object_function_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::OBJECT_FUNCTION_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_object_function_prototype_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::OBJECT_FUNCTION_PROTOTYPE_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_object_to_string(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::OBJECT_TO_STRING as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_object_value_of_function(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::OBJECT_VALUE_OF_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_perform_promise_then(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::PERFORM_PROMISE_THEN_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_promise_all(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::PROMISE_ALL_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_promise_all_settled(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::PROMISE_ALL_SETTLED_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_promise_any(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::PROMISE_ANY_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_promise_prototype(this: *mut Self, value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::PROMISE_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_promise_resolve(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::PROMISE_RESOLVE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_promise_then(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::PROMISE_THEN_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_promise_withresolvers_result_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::PROMISE_WITHRESOLVERS_RESULT_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_proxy_callable_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::PROXY_CALLABLE_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_proxy_constructor_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::PROXY_CONSTRUCTOR_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_proxy_function(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::PROXY_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_proxy_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::PROXY_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_proxy_revocable_result_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::PROXY_REVOCABLE_RESULT_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_recorder_context_id(this: *mut Self, value: Tagged_Object) {
        Self::set_ReleaseStoreTag(this, Self::RECORDER_CONTEXT_ID as i32, value, UPDATE_WRITE_BARRIER, kReleaseStore);
    }

    #[inline]
    pub unsafe fn set_reflect_apply(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::REFLECT_APPLY_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_reflect_construct(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::REFLECT_CONSTRUCT_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_exec_function(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::REGEXP_EXEC_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_last_match_info(
        this: *mut Self,
        value: internal_Tagged_c3d49<RegExpMatchInfo, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::REGEXP_LAST_MATCH_INFO_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_match_all_function(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::REGEXP_MATCH_ALL_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_match_function(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::REGEXP_MATCH_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_prototype(this: *mut Self, value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::REGEXP_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_prototype_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::REGEXP_PROTOTYPE_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_replace_function(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::REGEXP_REPLACE_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_result_indices_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::REGEXP_RESULT_INDICES_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_result_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::REGEXP_RESULT_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_result_with_indices_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::REGEXP_RESULT_WITH_INDICES_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_search_function(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::REGEXP_SEARCH_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_regexp_split_function(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::REGEXP_SPLIT_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_retained_maps(this: *mut Self, value: Tagged_Object) {
        Self::set_ReleaseStoreTag(this, Self::RETAINED_MAPS as i32, value, UPDATE_WRITE_BARRIER, kReleaseStore);
    }

    #[inline]
    pub unsafe fn set_script_context_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SCRIPT_CONTEXT_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_script_context_table(
        this: *mut Self,
        value: internal_Tagged_c3d49<ScriptContextTable, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SCRIPT_CONTEXT_TABLE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_script_execution_callback(this: *mut Self, value: Tagged_Object) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SCRIPT_EXECUTION_CALLBACK_INDEX as i32,
            value,
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_security_token(this: *mut Self, value: Tagged_Object) {
        Self::set_ReleaseStoreTag(this, Self::SECURITY_TOKEN_INDEX as i32, value, UPDATE_WRITE_BARRIER, kReleaseStore);
    }

    #[inline]
    pub unsafe fn set_serialized_objects(this: *mut Self, value: Tagged_HeapObject) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SERIALIZED_OBJECTS as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_set_add(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SET_ADD_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_set_delete(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SET_DELETE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_set_has(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SET_HAS_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_set_key_value_iterator_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SET_KEY_VALUE_ITERATOR_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_set_unit8_array_result_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SET_UINT8_ARRAY_RESULT_MAP as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_set_value_iterator_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SET_VALUE_ITERATOR_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_shadow_realm_import_value_rejected(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SHADOW_REALM_IMPORT_VALUE_REJECTED_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_sloppy_arguments_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SLOPPY_ARGUMENTS_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_slow_aliased_arguments_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SLOW_ALIASED_ARGUMENTS_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_slow_object_with_null_prototype_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SLOW_OBJECT_WITH_NULL_PROTOTYPE_MAP as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_slow_object_with_object_prototype_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SLOW_OBJECT_WITH_OBJECT_PROTOTYPE_MAP as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_slow_template_instantiations_cache(
        this: *mut Self,
        value: internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SLOW_TEMPLATE_INSTANTIATIONS_CACHE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_strict_arguments_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::STRICT_ARGUMENTS_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_string_function_prototype_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::STRING_FUNCTION_PROTOTYPE_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_symbol_function(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::SYMBOL_FUNCTION_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_template_weakmap(this: *mut Self, value: Tagged_HeapObject) {
        Self::set_ReleaseStoreTag(
            this,
            Self::TEMPLATE_WEAKMAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_temporal_get_epoch_nanoseconds_callback(this: *mut Self, value: Tagged_Object) {
        Self::set_ReleaseStoreTag(
            this,
            Self::TEMPORAL_GET_EPOCH_NANOSECONDS_CALLBACK_INDEX as i32,
            value,
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_temporal_object(this: *mut Self, value: Tagged_HeapObject) {
        Self::set_ReleaseStoreTag(
            this,
            Self::TEMPORAL_OBJECT_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_typed_array_function(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::TYPED_ARRAY_FUN_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_typed_array_prototype(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::TYPED_ARRAY_PROTOTYPE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_unit8_array_result_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::SET_UINT8_ARRAY_RESULT_MAP as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_valid_iterator_wrapper_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::VALID_ITERATOR_WRAPPER_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_value_iterator_map(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::SET_VALUE_ITERATOR_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_wasm_debug_maps(this: *mut Self, value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::WASM_DEBUG_MAPS as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_wasm_exported_function_map(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::WASM_EXPORTED_FUNCTION_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_wasm_js_tag(this: *mut Self, value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::WASM_JS_TAG_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_wasm_memory_map_descriptor_constructor(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::WASM_MEMORY_MAP_DESCRIPTOR_CONSTRUCTOR_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_wasm_memory_map_descriptor_template(
        this: *mut Self,
        value: internal_Tagged_c3d49<ObjectTemplateInfo, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::WASM_MEMORY_MAP_DESCRIPTOR_TEMPLATE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_wasm_webassembly_object(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) {
        Self::set_ReleaseStoreTag(
            this,
            Self::WASM_WEBASSEMBLY_OBJECT_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_weakmap_delete(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::WEAKMAP_DELETE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_weakmap_get(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::WEAKMAP_GET_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_weakmap_set(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::WEAKMAP_SET_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_weakset_add(this: *mut Self, value: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::WEAKSET_ADD_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_with_context_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::WITH_CONTEXT_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn set_wrapped_function_map(this: *mut Self, value: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Self::set_ReleaseStoreTag(
            this,
            Self::WRAPPED_FUNCTION_MAP_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn shared_array_buffer_fun(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::SHARED_ARRAY_BUFFER_FUN_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn sloppy_arguments_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::SLOPPY_ARGUMENTS_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn sloppy_arguments_map_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::SLOPPY_ARGUMENTS_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn slow_aliased_arguments_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::SLOW_ALIASED_ARGUMENTS_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn slow_object_with_null_prototype_map(
        this: *const Self,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::SLOW_OBJECT_WITH_NULL_PROTOTYPE_MAP as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn slow_object_with_null_prototype_map_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::SLOW_OBJECT_WITH_NULL_PROTOTYPE_MAP as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn slow_object_with_object_prototype_map(
        this: *const Self,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::SLOW_OBJECT_WITH_OBJECT_PROTOTYPE_MAP as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn slow_template_instantiations_cache(
        this: *const Self,
    ) -> internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
            Self::get_RelaxedLoadTag(this, Self::SLOW_TEMPLATE_INSTANTIATIONS_CACHE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn strict_arguments_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::STRICT_ARGUMENTS_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn strict_arguments_map_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::STRICT_ARGUMENTS_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn string_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::STRING_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn string_function_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get(this, Self::STRING_FUNCTION_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn suppressed_error_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::SUPPRESSED_ERROR_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn symbol_function(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get(this, Self::SYMBOL_FUNCTION_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn syntax_error_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::SYNTAX_ERROR_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn template_weakmap(this: *const Self) -> Tagged_HeapObject {
        Cast_HeapObject_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::TEMPLATE_WEAKMAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn temporal_duration_function(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::JS_TEMPORAL_DURATION_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn temporal_get_epoch_nanoseconds_callback(this: *const Self) -> Tagged_Object {
        Cast_Object_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::TEMPORAL_GET_EPOCH_NANOSECONDS_CALLBACK_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn temporal_instant_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::JS_TEMPORAL_INSTANT_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn temporal_object(this: *const Self) -> Tagged_HeapObject {
        Cast_HeapObject_Object_Tagged(
            Self::get_RelaxedLoadTag(this, Self::TEMPORAL_OBJECT_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn temporal_plain_date_function(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::JS_TEMPORAL_PLAIN_DATE_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn temporal_plain_date_time_function(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::JS_TEMPORAL_PLAIN_DATE_TIME_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn temporal_plain_month_day_function(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::JS_TEMPORAL_PLAIN_MONTH_DAY_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn temporal_plain_time_function(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::JS_TEMPORAL_PLAIN_TIME_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn temporal_plain_year_month_function(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::JS_TEMPORAL_PLAIN_YEAR_MONTH_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn temporal_zoned_date_time_function(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::JS_TEMPORAL_ZONED_DATE_TIME_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn type_error_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::TYPE_ERROR_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn typed_array_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::TYPED_ARRAY_FUN_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn typed_array_prototype(this: *const Self) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::TYPED_ARRAY_PROTOTYPE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn uri_error_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::URI_ERROR_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_compile_error_function(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::WASM_COMPILE_ERROR_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_debug_maps(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
            Self::get_RelaxedLoadTag(this, Self::WASM_DEBUG_MAPS as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_exception_constructor(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::WASM_EXCEPTION_CONSTRUCTOR_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_exported_function_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::WASM_EXPORTED_FUNCTION_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_global_constructor(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::WASM_GLOBAL_CONSTRUCTOR_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_instance_constructor(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::WASM_INSTANCE_CONSTRUCTOR_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_js_tag(this: *const Self) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::WASM_JS_TAG_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_link_error_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::WASM_LINK_ERROR_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_memory_constructor(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::WASM_MEMORY_CONSTRUCTOR_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_memory_map_descriptor_template(
        this: *const Self,
    ) -> internal_Tagged_c3d49<ObjectTemplateInfo, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<ObjectTemplateInfo>(
            Self::get_RelaxedLoadTag(this, Self::WASM_MEMORY_MAP_DESCRIPTOR_TEMPLATE_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_module_constructor(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::WASM_MODULE_CONSTRUCTOR_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_runtime_error_function(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::WASM_RUNTIME_ERROR_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_suspend_error_function(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::WASM_SUSPEND_ERROR_FUNCTION_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_suspending_constructor(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::WASM_SUSPENDING_CONSTRUCTOR_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_table_constructor(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::WASM_TABLE_CONSTRUCTOR_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_tag_constructor(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::get_RelaxedLoadTag(this, Self::WASM_TAG_CONSTRUCTOR_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn wasm_webassembly_object(this: *const Self) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
            Self::get_RelaxedLoadTag(this, Self::WASM_WEBASSEMBLY_OBJECT_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn with_context_map(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get_RelaxedLoadTag(this, Self::WITH_CONTEXT_MAP_INDEX as i32, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn with_context_map_AcquireLoadTag(
        this: *const Self,
        tag: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Self::get(this, Self::WITH_CONTEXT_MAP_INDEX as i32, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetInitialJSArrayMap(
        this: *const Self,
        kind: ElementsKind,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        if !IsFastElementsKind(kind) {
            return internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        }
        let initial_js_array_map = Self::get_RelaxedLoadTag(this, Self::ArrayMapIndex(kind), kRelaxedLoad);
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            initial_js_array_map,
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl NativeContext {
    #[inline]
    pub unsafe fn microtask_queue(this: *const Self) -> *mut MicrotaskQueue {
        let isolate = IsolateForPointerCompression::new_Isolate(Isolate::Current());
        Self::microtask_queue_IsolateForPointerCompression(this, isolate)
    }

    #[inline]
    pub unsafe fn microtask_queue_IsolateForPointerCompression(
        this: *const Self,
        isolate: IsolateForPointerCompression,
    ) -> *mut MicrotaskQueue {
        HeapObject::ReadCppHeapPointerField_28672_28672(
            &raw const (*this).base.base,
            Self::kMicrotaskQueueOffset as usize,
            isolate,
        ) as *mut MicrotaskQueue
    }

    #[inline]
    pub unsafe fn set_microtask_queue(
        this: *mut Self,
        isolate: IsolateForPointerCompression,
        queue: *mut MicrotaskQueue,
    ) {
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            &raw mut (*this).base.base,
            Self::kMicrotaskQueueOffset as usize,
            isolate,
            queue as usize,
            kMicrotaskQueueTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<Self>(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            ),
            HeapObject::RawCppHeapPointerField(&raw const (*this).base.base, Self::kMicrotaskQueueOffset as i32),
            queue as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn init_microtask_queue(
        this: *mut Self,
        isolate: IsolateForPointerCompression,
        queue: *mut MicrotaskQueue,
    ) {
        HeapObject::SetupLazilyInitializedCppHeapPointerField(
            &raw mut (*this).base.base,
            Self::kMicrotaskQueueOffset as usize,
        );
        if !queue.is_null() {
            Self::set_microtask_queue(this, isolate, queue);
        }
    }

    // TODO(neis): Move some stuff from Context here.

    #[inline]
    pub unsafe fn HasSameSecurityTokenAs(
        this: *const Self,
        that: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
    ) -> bool {
        op_eq(&raw const (*this).base.base, that.base.base)
            || Context::security_token(this as *const Context)
                .base
                .op_eq::<1>(Context::security_token(that.op_arrow() as *const Context).base)
    }

    #[inline]
    pub unsafe fn global_proxy(this: *const Self) -> internal_Tagged_c3d49<JSGlobalProxy, Tagged_HeapObject> {
        Context::global_proxy_object(this as *const Context)
    }

    /// Returns whether the context is detached or not.
    #[inline]
    pub unsafe fn IsDetached(this: *const Self) -> bool {
        JSGlobalObject::IsDetached(Self::global_object(this).op_arrow())
    }

    #[inline]
    pub unsafe fn global_object(this: *const Self) -> internal_Tagged_c3d49<JSGlobalObject, Tagged_HeapObject> {
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSGlobalObject>(
            Context::extension(this as *const Context),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Caution, hack: this getter ignores the AcquireLoadTag. The global_object
    /// slot is safe to read concurrently since it is immutable after
    /// initialization.  This function should *not* be used from anywhere other
    /// than heap-refs.cc.
    /// TODO(jgruber): Remove this function after NativeContextRef is actually
    /// never serialized and BROKER_NATIVE_CONTEXT_FIELDS is removed.
    #[inline]
    pub unsafe fn global_object_AcquireLoadTag(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> internal_Tagged_c3d49<JSGlobalObject, Tagged_HeapObject> {
        Self::global_object(this)
    }

    #[inline]
    pub unsafe fn synchronized_set_script_context_table(
        this: *mut Self,
        script_context_table: internal_Tagged_c3d49<ScriptContextTable, Tagged_HeapObject>,
    ) {
        Self::set(
            this,
            Context::SCRIPT_CONTEXT_TABLE_INDEX as i32,
            Tagged_Object::new_TaggedImpl_1_usize(script_context_table.base.base),
            UPDATE_WRITE_BARRIER,
            kReleaseStore,
        );
    }

    #[inline]
    pub unsafe fn synchronized_script_context_table(
        this: *const Self,
    ) -> internal_Tagged_c3d49<ScriptContextTable, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScriptContextTable>(
            Context::get(this as *const Context, Context::SCRIPT_CONTEXT_TABLE_INDEX as i32, kAcquireLoad),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn TypedArrayElementsKindToCtorMap(
        this: *const Self,
        element_kind: ElementsKind,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        let ctor_index = Context::FIRST_FIXED_TYPED_ARRAY_FUN_INDEX
            .wrapping_add(element_kind as i32)
            .wrapping_sub(FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32);
        let map = internal_Cast_T_SourceLocation_520_d1ea1::<Map, Map>(
            JSFunction::initial_map(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                    Context::get_RelaxedLoadTag(this as *const Context, ctor_index, kRelaxedLoad),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        map
    }

    #[inline]
    pub unsafe fn TypedArrayElementsKindToRabGsabCtorMap(
        this: *const Self,
        element_kind: ElementsKind,
    ) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        let ctor_index = Context::FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX
            .wrapping_add(element_kind as i32)
            .wrapping_sub(FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32);
        let map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
            Context::get_RelaxedLoadTag(this as *const Context, ctor_index, kRelaxedLoad),
            SourceLocation::CurrentIfDebug(),
        );
        map
    }
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, state: ContextCell_State) -> *mut ostream {
    match state {
        ContextCell::kConst => {
            op_shl_char_traits_i8_i8_ptr(os, c"const".as_ptr());
        }
        ContextCell::kSmi => {
            op_shl_char_traits_i8_i8_ptr(os, c"smi".as_ptr());
        }
        ContextCell::kInt32 => {
            op_shl_char_traits_i8_i8_ptr(os, c"int32".as_ptr());
        }
        ContextCell::kFloat64 => {
            op_shl_char_traits_i8_i8_ptr(os, c"float64".as_ptr());
        }
        ContextCell::kDetached => {
            op_shl_char_traits_i8_i8_ptr(os, c"detached".as_ptr());
        }
        _ => {}
    }
    os
}

impl ContextCell {
    #[inline]
    pub unsafe fn state(this: *const Self) -> ContextCell_State {
        __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(&raw const (*this).state_.base, memory_order_acquire)
    }

    #[inline]
    pub unsafe fn set_state(this: *mut Self, state: ContextCell_State) {
        __atomic_base_i32_0::store(&raw mut (*this).state_.base, state, memory_order_release);
    }

    #[inline]
    pub unsafe fn dependent_code(this: *const Self) -> internal_Tagged_c3d49<DependentCode, Tagged_HeapObject> {
        (*this).dependent_code_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_dependent_code(
        this: *mut Self,
        value: internal_Tagged_c3d49<DependentCode, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_DependentCode::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).dependent_code_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn tagged_value(this: *const Self) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
        TaggedMember_JSAny::internal_Relaxed_Load_const_9bd37(&raw const (*this).tagged_value_)
    }

    #[inline]
    pub unsafe fn set_tagged_value(
        this: *mut Self,
        value: internal_Tagged_351e1<JSAny, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_JSAny::internal_Relaxed_Store_HeapObject_ptr_T_WriteBarrierMode_b1fd5(
            &raw mut (*this).tagged_value_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_smi_value(this: *mut Self, value: Tagged_Smi) {
        TaggedMember_JSAny::internal_Relaxed_Store_HeapObject_ptr_T_WriteBarrierMode_b1fd5(
            &raw mut (*this).tagged_value_,
            this as *mut HeapObject,
            internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_Tagged_Smi_674_36c61(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn clear_tagged_value(this: *mut Self) {
        Self::set_tagged_value(
            this,
            internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_Tagged_Smi_674_36c61(Smi::FromInt(0)),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn float64_value(this: *const Self) -> f64 {
        UnalignedDoubleMember::value(&raw const (*this).double_value_)
    }

    #[inline]
    pub unsafe fn set_float64_value(this: *mut Self, value: f64) {
        UnalignedDoubleMember::set_value(&raw mut (*this).double_value_, value);
    }

    #[inline]
    pub unsafe fn int32_value(this: *const Self) -> i32 { *(&raw const (*this).double_value_ as *const i32) }

    #[inline]
    pub unsafe fn set_int32_value(this: *mut Self, value: i32) {
        *(&raw mut (*this).double_value_ as *mut i32) = value;
    }
}

impl ScriptContextTable {
    pub unsafe fn New(isolate: *mut Isolate, capacity: u32, allocation: AllocationType) -> Handle<Self> {
        let names = HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__e70a0(isolate, 16, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result =
            TaggedArrayBase_442b::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_8c855(
                isolate,
                capacity,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            );
        Self::set_length(result.internal_op_arrow_const_e867b().op_arrow(), 0, kReleaseStore);
        Self::set_names_to_context_index(
            result.internal_op_arrow_const_e867b().op_arrow(),
            names.internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_442b::internal_RawFieldOfFirstElement_const_138f1(
                result.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_442b,
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(roots.undefined_value()),
            capacity as usize,
        );
        result
    }
}

/// Adds local names from `script_context` to the hash table.
pub unsafe fn AddLocalNamesFromContext(
    isolate: *mut Isolate,
    mut names_table: Handle<NameToIndexHashTable>,
    script_context: DirectHandle<Context>,
    ignore_duplicates: bool,
    script_context_index: i32,
) -> Handle<NameToIndexHashTable> {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_Isolate_ptr_439a9(
        Context::scope_info(script_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let local_count = ScopeInfo::ContextLocalCount(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    names_table =
        HashTable::<NameToIndexHashTable, NameToIndexShape>::EnsureCapacity_Isolate_Handle_Handle_NameToIndexHashTable(
            isolate,
            names_table,
            local_count,
            allocation_type::kYoung,
        );
    let range_1 = ScopeInfo::IterateLocalNames(scope_info);
    let mut begin_1 =
        ScopeInfo_LocalNamesRange::<DirectHandle<ScopeInfo>>::internal_begin_const_61a4a(&raw const range_1);
    let end_1 = ScopeInfo_LocalNamesRange::<DirectHandle<ScopeInfo>>::internal_end_const_7bf7f(&raw const range_1);
    while op_ne::<DirectHandle<ScopeInfo>>(begin_1, end_1) {
        'next: {
            let it = ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::op_deref(&raw const begin_1);
            let name = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                    ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::internal_name_const_f27d8(it),
                ),
                isolate,
            );
            if ignore_duplicates {
                let hash = NameToIndexShape::Hash(roots, name.internal_op_deref_const_6bcd5()) as i32;
                if HashTable::<NameToIndexHashTable, NameToIndexShape>::FindEntry_ReadOnlyRoots_Tagged_Name_i32(
                    names_table.internal_op_arrow_const_e867b().op_arrow()
                        as *mut HashTable<NameToIndexHashTable, NameToIndexShape>,
                    roots,
                    name.internal_op_deref_const_6bcd5(),
                    hash,
                )
                .is_found()
                {
                    break 'next;
                }
            }
            names_table = NameToIndexHashTable::Add_Isolate(isolate, names_table, name, script_context_index);
        }
        ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::internal_op_inc_96c5c(&raw mut begin_1);
    }
    names_table
}

impl ScriptContextTable {
    pub unsafe fn Add(
        isolate: *mut Isolate,
        table: Handle<Self>,
        script_context: DirectHandle<Context>,
        ignore_duplicates: bool,
    ) -> Handle<Self> {
        let old_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut Self::length(
            table.internal_op_arrow_const_e867b().op_arrow(),
            kAcquireLoad,
        ));
        let new_length = old_length.wrapping_add(1);
        let mut result = table;
        let old_capacity = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut TaggedArrayBase_442b::internal_capacity_const_4ef1a(
                table.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_442b
            ),
        );
        if old_length == old_capacity {
            let new_capacity = TaggedArrayBase_442b::NewCapacityForIndex(old_length, old_capacity);
            let new_table = Self::New(isolate, new_capacity, allocation_type::kYoung);
            Self::set_length(new_table.internal_op_arrow_const_e867b().op_arrow(), old_length, kReleaseStore);
            Self::set_names_to_context_index(
                new_table.internal_op_arrow_const_e867b().op_arrow(),
                Self::names_to_context_index(table.internal_op_arrow_const_e867b().op_arrow()),
                UPDATE_WRITE_BARRIER,
            );
            TaggedArrayBase_442b::CopyElements_Tagged_ScriptContextTable(
                isolate,
                new_table.internal_op_deref_const_a21ff(),
                0,
                table.internal_op_deref_const_a21ff(),
                0,
                old_length,
                kDefaultMode,
            );
            result = new_table;
        }
        let mut names_table = Handle::<NameToIndexHashTable>::internal_new_T_Isolate_ptr_8d6f3(
            Self::names_to_context_index(result.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        names_table =
            AddLocalNamesFromContext(isolate, names_table, script_context, ignore_duplicates, old_length as i32);
        Self::set_names_to_context_index(
            result.internal_op_arrow_const_e867b().op_arrow(),
            names_table.internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        TaggedArrayBase_442b::set_Tagged_Context(
            result.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_442b,
            old_length,
            script_context.internal_op_deref_const_6bcd5(),
            kReleaseStore,
            kDefaultMode,
        );
        Self::set_length(result.internal_op_arrow_const_e867b().op_arrow(), new_length, kReleaseStore);
        result
    }
}

impl Context {
    pub unsafe fn FunctionMapIndex(kind: FunctionKind, has_shared_name: bool) -> i32 {
        if IsClassConstructor(kind) {
            // Like the function map, but with no 'name' accessor. 'name'
            // needs to be the last property and it is added during instantiation,
            // in case a static property with the same name exists"
            return Self::CLASS_FUNCTION_MAP_INDEX as i32;
        }
        let base: i32 = if IsGeneratorFunction(kind) {
            (if IsAsyncFunction(kind) {
                Self::ASYNC_GENERATOR_FUNCTION_MAP_INDEX
            } else {
                Self::GENERATOR_FUNCTION_MAP_INDEX
            }) as i32
        } else if IsAsyncFunction(kind) || IsModuleWithTopLevelAwait(kind) {
            Self::ASYNC_FUNCTION_MAP_INDEX as i32
        } else if IsFunctionWithoutPrototype(kind) {
            Self::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX as i32
        } else {
            Self::FUNCTION_MAP_INDEX as i32
        };
        let offset = !has_shared_name as i32;
        base.wrapping_add(offset)
    }

    /// Initializes the variable slots of the context. Lexical variables that need
    /// initialization are filled with the hole.
    pub unsafe fn Initialize(this: *mut Self, isolate: *mut Isolate) {
        let scope_info = Self::scope_info(this);
        let header = ScopeInfo::ContextHeaderLength(scope_info.op_arrow());
        let mut var: i32 = 0;
        while var < ScopeInfo::ContextLocalCount(scope_info.op_arrow()) {
            if ScopeInfo::ContextLocalInitFlag(scope_info.op_arrow(), var) == kNeedsInitialization {
                Self::set(
                    this,
                    header.wrapping_add(var),
                    Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).tdz_hole_value().base.base.base,
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
            var = var.wrapping_add(1);
        }
    }
}

impl ScriptContextTable {
    /// Lookup a variable `name` in a ScriptContextTable.
    /// If it returns true, the variable is found and `result` contains
    /// valid information about its location.
    /// If it returns false, `result` is untouched.
    pub unsafe fn Lookup(this: *mut Self, name: DirectHandle<String_>, result: *mut VariableLookupResult) -> bool {
        let int_index = NameToIndexHashTable::Lookup(
            Self::names_to_context_index(this).op_arrow(),
            internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                name.internal_op_deref_const_6bcd5(),
            ),
        );
        if int_index == -1 {
            return false;
        }
        let index = int_index as u32;
        let context = Self::get(this, index);
        let slot_index = ScopeInfo::ContextSlotIndex_VariableLookupResult_ptr(
            Context::scope_info(context.op_arrow()).op_arrow(),
            name.internal_op_deref_const_6bcd5(),
            result,
        );
        if slot_index < 0 {
            return false;
        }
        (*result).context_index = index;
        (*result).slot_index = slot_index;
        true
    }
}

impl Context {
    pub unsafe fn is_declaration_context(this: *const Self) -> bool {
        if Self::IsFunctionContext(this)
            || Is_NativeContext(this as *const HeapObject)
            || Self::IsScriptContext(this)
            || Self::IsModuleContext(this)
        {
            return true;
        }
        if Self::IsEvalContext(this) {
            return ScopeInfo::language_mode(Self::scope_info(this).op_arrow()) == language_mode::kStrict;
        }
        if !Self::IsBlockContext(this) {
            return false;
        }
        ScopeInfo::is_declaration_scope(Self::scope_info(this).op_arrow())
    }

    /// Get the context where var declarations will be hoisted to, which
    /// may be the context itself.
    pub unsafe fn declaration_context(this: *const Self) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        let mut current = internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this);
        while !Self::is_declaration_context(current.op_arrow()) {
            current = Self::previous(current.op_arrow());
        }
        current
    }

    /// Get the next closure's context on the context chain.
    pub unsafe fn closure_context(this: *const Self) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        let mut current = internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this);
        while !Self::IsFunctionContext(current.op_arrow())
            && !Self::IsScriptContext(current.op_arrow())
            && !Self::IsModuleContext(current.op_arrow())
            && !IsNativeContext_Tagged_HeapObject(current.base)
            && !Self::IsEvalContext(current.op_arrow())
        {
            current = Self::previous(current.op_arrow());
        }
        current
    }

    pub unsafe fn extension_object(this: *const Self) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        let object = Self::extension(this);
        if IsUndefined_Tagged_HeapObject(object) {
            return internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::new();
        }
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSObject>(object, SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn extension_receiver(this: *const Self) -> internal_Tagged_c3d49<JSReceiver, Tagged_HeapObject> {
        if Self::IsWithContext(this) {
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSReceiver>(
                Self::extension(this),
                SourceLocation::CurrentIfDebug(),
            )
        } else {
            internal_Tagged_c3d49::<JSReceiver, Tagged_HeapObject>::internal_new_T_768_2b277::<JSObject>(
                Self::extension_object(this),
            )
        }
    }

    /// Find the module context (assuming there is one) and return the associated
    /// module object.
    pub unsafe fn module(this: *const Self) -> internal_Tagged_c3d49<SourceTextModule, Tagged_HeapObject> {
        let mut current = internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this);
        while !Self::IsModuleContext(current.op_arrow()) {
            current = Self::previous(current.op_arrow());
        }
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SourceTextModule>(
            Self::extension(current.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Get the script context by traversing the context chain.
    pub unsafe fn script_context(this: *const Self) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        let mut current = internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this);
        while !Self::IsScriptContext(current.op_arrow()) {
            current = Self::previous(current.op_arrow());
        }
        current
    }
}

/// *
/// Lookups a property in an object environment, taking the unscopables into
/// account. This is used For HasBinding spec algorithms for ObjectEnvironment.
pub unsafe fn UnscopableLookup(it: *mut LookupIterator, is_with_context: bool) -> Maybe<bool> {
    let isolate = LookupIterator::isolate(it);
    let found = JSReceiver::HasProperty(it);
    if !is_with_context || found.v8_IsNothing_const_179c1() || !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found)
    {
        return found;
    }
    let mut unscopables = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSReceiver>(
            LookupIterator::GetReceiver(it),
            SourceLocation::CurrentIfDebug(),
        ),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_unscopables_symbol_9c9d0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
    )
    .internal_To_T_const_85_50569(&raw mut unscopables)
    {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    if !IsJSReceiver(unscopables.internal_op_deref_const_1a7e3()) {
        return v8_Just_T_148_b0ff5::<bool>(true);
    }
    let mut blocklist = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(unscopables, SourceLocation::CurrentIfDebug()),
        LookupIterator::name(it),
    )
    .internal_To_T_const_85_50569(&raw mut blocklist)
    {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    v8_Just_T_148_b0ff5::<bool>(!Object::BooleanValue::<Isolate>(blocklist.internal_op_deref_const_1a7e3(), isolate))
}

pub unsafe fn GetAttributesForMode(mode: VariableMode) -> PropertyAttributes {
    if IsImmutableLexicalOrPrivateVariableMode(mode) { READ_ONLY } else { NONE }
}

impl Context {
    /// Lookup the slot called name, starting with the current context.
    /// There are three possibilities:
    ///
    /// 1) result->IsContext():
    ///    The binding was found in a context.  *index is always the
    ///    non-negative slot index.  *attributes is NONE for var and let
    ///    declarations, READ_ONLY for const declarations (never ABSENT).
    ///
    /// 2) result->IsJSObject():
    ///    The binding was found as a named property in a context extension
    ///    object (i.e., was introduced via eval), as a property on the subject
    ///    of with, or as a property of the global object.  *index is -1 and
    ///    *attributes is not ABSENT.
    ///
    /// 3) result->IsModule():
    ///    The binding was found in module imports or exports.
    ///     *attributes is never ABSENT. imports are READ_ONLY.
    ///
    /// 4) result.is_null():
    ///    There was no binding found, *index is always -1 and *attributes is
    ///    always ABSENT.
    pub unsafe fn Lookup(
        mut context: Handle<Self>,
        name: Handle<String_>,
        flags: ContextLookupFlags,
        index: *mut i32,
        attributes: *mut PropertyAttributes,
        init_flag: *mut InitializationFlag,
        variable_mode: *mut VariableMode,
        is_sloppy_function_name: *mut bool,
    ) -> Handle<Object> {
        let isolate = Isolate::Current();
        let follow_context_chain = (flags & FOLLOW_CONTEXT_CHAIN) != 0;
        let mut has_seen_debug_evaluate_context = false;
        *index = Self::kNotFound;
        *attributes = ABSENT;
        *init_flag = kCreatedInitialized;
        *variable_mode = variable_mode::kVar;
        if !is_sloppy_function_name.is_null() {
            *is_sloppy_function_name = false;
        }
        if FlagValues::trace_contexts.to_bool() {
            PrintF(c"Context::Lookup(".as_ptr(), rt::va!());
            ShortPrint__IO_FILE_ptr::<1>(name.internal_op_deref_const_a21ff().base.base, *stdout.p());
            PrintF(c")\n".as_ptr(), rt::va!());
        }
        'outer: loop {
            'next: {
                if FlagValues::trace_contexts.to_bool() {
                    PrintF(
                        c" - looking in context %p".as_ptr(),
                        rt::va!(
                            HeapObject::ptr(context.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                                as *mut rt::c_void
                        ),
                    );
                    if Self::IsScriptContext(context.internal_op_arrow_const_e867b().op_arrow()) {
                        PrintF(c" (script context)".as_ptr(), rt::va!());
                    }
                    if IsNativeContext_Tagged_HeapObject(context.internal_op_deref_const_a21ff().base) {
                        PrintF(c" (native context)".as_ptr(), rt::va!());
                    }
                    if Self::IsDebugEvaluateContext(context.internal_op_arrow_const_e867b().op_arrow()) {
                        PrintF(c" (debug context)".as_ptr(), rt::va!());
                    }
                    PrintF(c"\n".as_ptr(), rt::va!());
                }
                // 1. Check global objects, subjects of with, and extension objects.
                if (IsNativeContext_Tagged_HeapObject(context.internal_op_deref_const_a21ff().base)
                    || Self::IsWithContext(context.internal_op_arrow_const_e867b().op_arrow())
                    || Self::IsFunctionContext(context.internal_op_arrow_const_e867b().op_arrow())
                    || Self::IsBlockContext(context.internal_op_arrow_const_e867b().op_arrow()))
                    && Self::has_extension(context.internal_op_arrow_const_e867b().op_arrow())
                    && !Self::extension_receiver(context.internal_op_arrow_const_e867b().op_arrow()).base.is_null()
                {
                    let object = Handle::<JSReceiver>::internal_new_T_Isolate_ptr_8d6f3(
                        Self::extension_receiver(context.internal_op_arrow_const_e867b().op_arrow()),
                        isolate,
                    );
                    if IsNativeContext_Tagged_HeapObject(context.internal_op_deref_const_a21ff().base) {
                        if FlagValues::trace_contexts.to_bool() {
                            PrintF(c" - trying other script contexts\n".as_ptr(), rt::va!());
                        }
                        // Try other script contexts.
                        let script_contexts = Self::script_context_table(
                            Self::native_context(context.internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                                as *const Self,
                        );
                        let mut r = rt::room!(VariableLookupResult);
                        if ScriptContextTable::Lookup(
                            script_contexts.op_arrow(),
                            DirectHandle::<String_>::internal_new_T_674_f08ef(name),
                            &raw mut r,
                        ) {
                            let script_context = ScriptContextTable::get(script_contexts.op_arrow(), r.context_index);
                            if FlagValues::trace_contexts.to_bool() {
                                PrintF(
                                    c"=> found property in script context %d: %p\n".as_ptr(),
                                    rt::va!(r.context_index, script_context.base.base.ptr() as *mut rt::c_void),
                                );
                            }
                            *index = r.slot_index;
                            *variable_mode = r.mode;
                            *init_flag = r.init_flag;
                            *attributes = GetAttributesForMode(r.mode);
                            return Handle::<Object>::new_T_172::<Self>(
                                internal_handle_T_Isolate_ptr_72_3c72b::<Self>(script_context, isolate),
                            );
                        }
                    }
                    // Context extension objects needs to behave as if they have no
                    // prototype.  So even if we want to follow prototype chains, we need
                    // to only do a local lookup for context extension objects.
                    let maybe: Maybe<u32> = if (flags & FOLLOW_PROTOTYPE_CHAIN) == 0
                        || IsJSContextExtensionObject_Tagged_HeapObject(object.internal_op_deref_const_a21ff().base)
                    {
                        JSReceiver::GetOwnPropertyAttributes_DirectHandle_Name(
                            isolate,
                            DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(object),
                            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name),
                        )
                    } else {
                        // A with context will never bind "this", but debug-eval may look into
                        // a with context when resolving "this". Other synthetic variables such
                        // as new.target may be resolved as VariableMode::kDynamicLocal due to
                        // bug v8:5405 , skipping them here serves as a workaround until a more
                        // thorough fix can be applied.
                        // TODO(v8:5405): Replace this check with a DCHECK when resolution of
                        // of synthetic variables does not go through this code path.
                        if ScopeInfo::VariableIsSynthetic(name.internal_op_deref_const_a21ff()) {
                            v8_Just_T_148_b0ff5::<PropertyAttributes>(ABSENT)
                        } else {
                            rt::local!(it, LookupIterator);
                            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
                                it,
                                isolate,
                                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSReceiver>(object),
                                DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name),
                                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSReceiver>(object),
                                LookupIterator::DEFAULT,
                            );
                            let found = UnscopableLookup(
                                it,
                                Self::IsWithContext(context.internal_op_arrow_const_e867b().op_arrow()),
                            );
                            if found.v8_IsNothing_const_179c1() {
                                v8_Nothing_135_f3b17()
                            } else {
                                // Luckily, consumers of |maybe| only care whether the property
                                // was absent or not, so we can return a dummy |NONE| value
                                // for its attributes when it was present.
                                v8_Just_T_148_b0ff5::<PropertyAttributes>(
                                    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
                                        NONE
                                    } else {
                                        ABSENT
                                    },
                                )
                            }
                        }
                    };
                    if maybe.v8_IsNothing_const_179c1() {
                        return Handle::<Object>::new();
                    }
                    *attributes = Maybe::<u32>::v8_FromJust_const_fc48b(&raw const maybe);
                    if Maybe::<u32>::v8_FromJust_const_fc48b(&raw const maybe) != ABSENT {
                        if FlagValues::trace_contexts.to_bool() {
                            PrintF(
                                c"=> found property in context object %p\n".as_ptr(),
                                rt::va!(HeapObject::ptr(
                                    object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                                ) as *mut rt::c_void),
                            );
                        }
                        return Handle::<Object>::new_T_172::<JSReceiver>(object);
                    }
                }
                // 2. Check the context proper if it has slots.
                if Self::IsFunctionContext(context.internal_op_arrow_const_e867b().op_arrow())
                    || Self::IsBlockContext(context.internal_op_arrow_const_e867b().op_arrow())
                    || Self::IsScriptContext(context.internal_op_arrow_const_e867b().op_arrow())
                    || Self::IsEvalContext(context.internal_op_arrow_const_e867b().op_arrow())
                    || Self::IsModuleContext(context.internal_op_arrow_const_e867b().op_arrow())
                    || Self::IsCatchContext(context.internal_op_arrow_const_e867b().op_arrow())
                {
                    // Use serialized scope information of functions and blocks to search
                    // for the context index.
                    let scope_info = Self::scope_info(context.internal_op_arrow_const_e867b().op_arrow());
                    let mut lookup_result = rt::room!(VariableLookupResult);
                    let slot_index = ScopeInfo::ContextSlotIndex_VariableLookupResult_ptr(
                        scope_info.op_arrow(),
                        name.internal_op_deref_const_a21ff(),
                        &raw mut lookup_result,
                    );
                    if slot_index >= 0 {
                        // Re-direct lookup to the ScriptContextTable in case we find a hole in
                        // a REPL script context. REPL scripts allow re-declaration of
                        // script-level let bindings. The value itself is stored in the script
                        // context of the first script that declared a variable, all other
                        // script contexts will contain 'the hole' for that particular name.
                        if ScopeInfo::IsReplModeScope(scope_info.op_arrow())
                            && Self::IsElementTdzHole(context.internal_op_arrow_const_e867b().op_arrow(), slot_index)
                        {
                            context = Handle::<Self>::internal_new_T_Isolate_ptr_8d6f3(
                                Self::previous(context.internal_op_arrow_const_e867b().op_arrow()),
                                isolate,
                            );
                            break 'next;
                        }
                        if FlagValues::trace_contexts.to_bool() {
                            PrintF(
                                c"=> found local in context slot %d (mode = %hhu)\n".as_ptr(),
                                rt::va!(slot_index, lookup_result.mode as i32),
                            );
                        }
                        *index = slot_index;
                        *variable_mode = lookup_result.mode;
                        *init_flag = lookup_result.init_flag;
                        *attributes = GetAttributesForMode(lookup_result.mode);
                        return Handle::<Object>::new_T_172::<Self>(context);
                    }
                    // Check the slot corresponding to the intermediate context holding
                    // only the function name variable. It's conceptually (and spec-wise)
                    // in an outer scope of the function's declaration scope.
                    if follow_context_chain
                        && Self::IsFunctionContext(context.internal_op_arrow_const_e867b().op_arrow())
                    {
                        let function_index = ScopeInfo::FunctionContextSlotIndex_Tagged_String_(
                            scope_info.op_arrow(),
                            name.internal_op_deref_const_a21ff(),
                        );
                        if function_index >= 0 {
                            if FlagValues::trace_contexts.to_bool() {
                                PrintF(
                                    c"=> found intermediate function in context slot %d\n".as_ptr(),
                                    rt::va!(function_index),
                                );
                            }
                            *index = function_index;
                            *attributes = READ_ONLY;
                            *init_flag = kCreatedInitialized;
                            *variable_mode = variable_mode::kConst;
                            if !is_sloppy_function_name.is_null()
                                && is_sloppy(ScopeInfo::language_mode(scope_info.op_arrow()))
                            {
                                *is_sloppy_function_name = true;
                            }
                            return Handle::<Object>::new_T_172::<Self>(context);
                        }
                    }
                    // Lookup variable in module imports and exports.
                    if Self::IsModuleContext(context.internal_op_arrow_const_e867b().op_arrow()) {
                        let mut mode: VariableMode = 0;
                        let mut flag: InitializationFlag = 0;
                        let mut maybe_assigned_flag: MaybeAssignedFlag = 0;
                        let cell_index = ScopeInfo::ModuleIndex(
                            scope_info.op_arrow(),
                            name.internal_op_deref_const_a21ff(),
                            &raw mut mode,
                            &raw mut flag,
                            &raw mut maybe_assigned_flag,
                            std::ptr::null_mut::<i32>(),
                        );
                        if cell_index != 0 {
                            if FlagValues::trace_contexts.to_bool() {
                                PrintF(c"=> found in module imports or exports\n".as_ptr(), rt::va!());
                            }
                            *index = cell_index;
                            *variable_mode = mode;
                            *init_flag = flag;
                            *attributes = if SourceTextModuleDescriptor::GetCellIndexKind(cell_index)
                                == SourceTextModuleDescriptor::kExport
                            {
                                GetAttributesForMode(mode)
                            } else {
                                READ_ONLY
                            };
                            return Handle::<Object>::new_T_172::<SourceTextModule>(
                                internal_handle_T_Isolate_ptr_72_3c72b::<SourceTextModule>(
                                    Self::module(context.internal_op_arrow_const_e867b().op_arrow()),
                                    isolate,
                                ),
                            );
                        }
                    }
                } else if Self::IsDebugEvaluateContext(context.internal_op_arrow_const_e867b().op_arrow()) {
                    has_seen_debug_evaluate_context = true;
                    // Check materialized locals.
                    let ext = Self::get_RelaxedLoadTag(
                        context.internal_op_arrow_const_e867b().op_arrow(),
                        Self::EXTENSION_INDEX as i32,
                        kRelaxedLoad,
                    );
                    if IsJSReceiver(ext) {
                        let extension = Handle::<JSReceiver>::internal_new_T_Isolate_ptr_8d6f3(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSReceiver>(
                                ext,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            isolate,
                        );
                        rt::local!(it, LookupIterator);
                        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
                            it,
                            isolate,
                            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSReceiver>(extension),
                            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name),
                            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSReceiver>(extension),
                            LookupIterator::DEFAULT,
                        );
                        let found = JSReceiver::HasProperty(it);
                        if found.v8_IsNothing_const_179c1() {
                            return Handle::<Object>::new();
                        }
                        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
                            *attributes = NONE;
                            return Handle::<Object>::new_T_172::<JSReceiver>(extension);
                        }
                    }
                    // Check the original context, but do not follow its context chain.
                    let obj = Self::get_RelaxedLoadTag(
                        context.internal_op_arrow_const_e867b().op_arrow(),
                        Self::WRAPPED_CONTEXT_INDEX as i32,
                        kRelaxedLoad,
                    );
                    if IsContext(obj) {
                        let wrapped_context = Handle::<Self>::internal_new_T_Isolate_ptr_8d6f3(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Self>(
                                obj,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            isolate,
                        );
                        let result = Self::Lookup(
                            wrapped_context,
                            name,
                            DONT_FOLLOW_CHAINS,
                            index,
                            attributes,
                            init_flag,
                            variable_mode,
                            is_sloppy_function_name,
                        );
                        if !result.base.is_null() {
                            return result;
                        }
                        // The lookup in the wrapped context can throw, e.g. when the subject
                        // of a with statement is a proxy or a deferred module namespace. Stop
                        // walking the context chain instead of continuing with an exception
                        // pending.
                        if Isolate::has_exception(isolate) {
                            if FlagValues::trace_contexts.to_bool() {
                                PrintF(c" - name lookup causes exception. Aborting.\n".as_ptr(), rt::va!());
                            }
                            return Handle::<Object>::new();
                        }
                        if follow_context_chain
                            && Self::IsFunctionContext(wrapped_context.internal_op_arrow_const_e867b().op_arrow())
                        {
                            let function_index = ScopeInfo::FunctionContextSlotIndex_Tagged_String_(
                                Self::scope_info(wrapped_context.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                                name.internal_op_deref_const_a21ff(),
                            );
                            if function_index >= 0 {
                                if FlagValues::trace_contexts.to_bool() {
                                    PrintF(
                                        c"=> found intermediate function in context slot %d\n".as_ptr(),
                                        rt::va!(function_index),
                                    );
                                }
                                *index = function_index;
                                *attributes = READ_ONLY;
                                *init_flag = kCreatedInitialized;
                                *variable_mode = variable_mode::kConst;
                                if !is_sloppy_function_name.is_null()
                                    && is_sloppy(ScopeInfo::language_mode(
                                        Self::scope_info(wrapped_context.internal_op_arrow_const_e867b().op_arrow())
                                            .op_arrow(),
                                    ))
                                {
                                    *is_sloppy_function_name = true;
                                }
                                return Handle::<Object>::new_T_172::<Self>(wrapped_context);
                            }
                        }
                    }
                }
                // 3. Prepare to continue with the previous (next outermost) context.
                if IsNativeContext_Tagged_HeapObject(context.internal_op_deref_const_a21ff().base) {
                    break 'outer;
                }
                // In case we saw any DebugEvaluateContext, we'll need to check the block
                // list before we can advance to properly "shadow" stack-allocated
                // variables.
                // Note that this implicitly skips the block list check for the
                // "wrapped" context lookup for DebugEvaluateContexts. In that case
                // `has_seen_debug_evaluate_context` will always be false.
                if has_seen_debug_evaluate_context
                    && IsEphemeronHashTable(Heap::locals_block_list_cache(Isolate::heap(isolate)))
                {
                    let scope_info = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<ScopeInfo>(
                        Self::scope_info(context.internal_op_arrow_const_e867b().op_arrow()),
                        isolate,
                    );
                    let maybe_outer_block_list = Isolate::LocalsBlockListCacheGet(isolate, scope_info);
                    if !IsTheHole_Tagged_HeapObject(maybe_outer_block_list.base)
                        && StringSet::Has(
                            internal_Cast_T_SourceLocation_520_31341::<
                                internal_Union_e13b5<TheHole, StringSet>,
                                StringSet,
                            >(maybe_outer_block_list, SourceLocation::CurrentIfDebug())
                            .op_arrow(),
                            isolate,
                            DirectHandle::<String_>::internal_new_T_674_f08ef(name),
                        )
                    {
                        if FlagValues::trace_contexts.to_bool() {
                            PrintF(c" - name is blocklisted. Aborting.\n".as_ptr(), rt::va!());
                        }
                        break 'outer;
                    }
                }
                context = Handle::<Self>::internal_new_T_Isolate_ptr_8d6f3(
                    Self::previous(context.internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                );
            }
            if !follow_context_chain {
                break;
            }
        }
        if FlagValues::trace_contexts.to_bool() {
            PrintF(c"=> no property/slot found\n".as_ptr(), rt::va!());
        }
        Handle::<Object>::null()
    }
}

pub unsafe fn DoubleFitsInInt32(value: f64) -> __Cr_optional_15d95<i32> {
    let int32_min: f64 = -2147483648.0;
    let int32_max: f64 = 2147483647.0;
    // Check -0.0 first.
    if value == 0.0 && signbit_void_f64(value) {
        return __Cr_optional_15d95::<i32>::__Cr_new_fc009();
    }
    let trunc_value: f64 = rt::math::trunc(value);
    if int32_min <= value && value <= int32_max && value == trunc_value {
        return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(rt::f64_to_i32(trunc_value));
    }
    __Cr_optional_15d95::<i32>::__Cr_new_fc009()
}

#[inline(always)]
pub unsafe fn IsEmptyDependentCode(
    value: internal_Tagged_c3d49<DependentCode, Tagged_HeapObject>,
    isolate: *mut Isolate,
) -> bool {
    value.base.base.op_eq::<1>(DependentCode::empty_dependent_code(&ReadOnlyRoots::new_Isolate_ptr(isolate)).base.base)
}

#[inline(always)]
pub unsafe fn NotifyContextCellStateWillChange(cell: DirectHandle<ContextCell>, isolate: *mut Isolate) {
    if !IsEmptyDependentCode(
        ContextCell::dependent_code(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    ) {
        DependentCode::DeoptimizeDependencyGroups_ContextCell(
            isolate,
            cell.internal_op_deref_const_6bcd5(),
            Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kContextCellChangedGroup),
        );
    }
}

#[inline(always)]
pub unsafe fn TransitionContextCellToUntagged(
    number: internal_Tagged_c3d49<HeapNumber, Tagged_HeapObject>,
    cell: DirectHandle<ContextCell>,
) {
    let double_value = HeapNumber::value(number.op_arrow());
    let mut int32_value = DoubleFitsInInt32(double_value);
    if int32_value.__Cr_to_bool_const_b2e93() {
        ContextCell::set_int32_value(
            cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut int32_value),
        );
        ContextCell::set_state(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(), ContextCell::kInt32);
    } else {
        ContextCell::set_float64_value(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(), double_value);
        ContextCell::set_state(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(), ContextCell::kFloat64);
    }
}

impl Context {
    pub unsafe fn Get(context: DirectHandle<Self>, index: i32, isolate: *mut Isolate) -> DirectHandle<Object> {
        let value = DirectHandle::<Object>::internal_new_T_674_f08ef(handle_Object(
            Self::get_RelaxedLoadTag(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                index,
                kRelaxedLoad,
            ),
            isolate,
        ));
        if IsTdzHole(value.internal_op_deref_const_1a7e3()) || !Is_ContextCell_Object(value) {
            return value;
        }
        let cell =
            internal_Cast_T_SourceLocation_520_cef79::<Object, ContextCell>(value, SourceLocation::CurrentIfDebug());
        match ContextCell::state(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            ContextCell::kConst | ContextCell::kSmi => {
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(
                    internal_handle_T_Isolate_ptr_72_a2e4f::<JSAny>(
                        ContextCell::tagged_value(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        isolate,
                    ),
                );
            }
            ContextCell::kInt32 => {
                if Smi::IsValid_i32(ContextCell::int32_value(
                    cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )) {
                    return DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(handle_Smi(
                        Smi::FromInt(ContextCell::int32_value(
                            cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        )),
                        isolate,
                    ));
                }
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
                    FactoryBase::<Factory>::NewHeapNumber::<0>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        ContextCell::int32_value(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as f64,
                    ),
                );
            }
            ContextCell::kFloat64 => {
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
                    FactoryBase::<Factory>::NewHeapNumber::<0>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        ContextCell::float64_value(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    ),
                );
            }
            ContextCell::kDetached => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Set(context: DirectHandle<Self>, index: i32, new_value: DirectHandle<Object>, isolate: *mut Isolate) {
        let old_value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Self::get_RelaxedLoadTag(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                index,
                kRelaxedLoad,
            ),
            isolate,
        );
        if !Self::HasContextCells(context.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            Self::set(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                index,
                new_value.internal_op_deref_const_1a7e3(),
                UPDATE_WRITE_BARRIER,
            );
            return;
        }
        if IsTdzHole(old_value.internal_op_deref_const_1a7e3()) {
            // Setting the initial value.
            let cell = Factory::NewContextCell(
                Isolate::factory(isolate),
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(new_value, SourceLocation::CurrentIfDebug()),
                allocation_type::kYoung,
            );
            Self::set(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                index,
                Tagged_Object::new_TaggedImpl_1_usize(cell.internal_op_deref_const_6bcd5().base.base),
                UPDATE_WRITE_BARRIER,
            );
            return;
        }
        if !Is_ContextCell_Object(old_value) {
            Self::set(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                index,
                new_value.internal_op_deref_const_1a7e3(),
                UPDATE_WRITE_BARRIER,
            );
            return;
        }
        if IsUndefinedContextCell(old_value.internal_op_deref_const_1a7e3()) {
            if IsUndefined(new_value.internal_op_deref_const_1a7e3()) {
                return;
            }
            if IsTdzHole(new_value.internal_op_deref_const_1a7e3()) {
                // This can happened in let-variable in function contexts.
                Self::set(
                    context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    index,
                    new_value.internal_op_deref_const_1a7e3(),
                    UPDATE_WRITE_BARRIER,
                );
                return;
            }
            let cell = Factory::NewContextCell(
                Isolate::factory(isolate),
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(new_value, SourceLocation::CurrentIfDebug()),
                allocation_type::kYoung,
            );
            Self::set(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                index,
                Tagged_Object::new_TaggedImpl_1_usize(cell.internal_op_deref_const_6bcd5().base.base),
                UPDATE_WRITE_BARRIER,
            );
            return;
        }
        let cell = internal_Cast_T_SourceLocation_520_cef79::<Object, ContextCell>(
            old_value,
            SourceLocation::CurrentIfDebug(),
        );
        match ContextCell::state(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            ContextCell::kConst => {
                // If we are assigning the same value, the property won't change.
                if ContextCell::tagged_value(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .base
                    .op_eq::<1>(new_value.internal_op_deref_const_1a7e3().base)
                {
                    return;
                }
                // If both values are HeapNumbers with the same double value, the property
                // won't change either.
                if internal_Is_T_202_e5513::<JSAny>(ContextCell::tagged_value(
                    cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )) && Is_HeapNumber_Object(new_value.internal_op_deref_const_1a7e3())
                {
                    let old_number = HeapNumber::value(
                        internal_Cast_T_SourceLocation_520_7b03b::<JSAny, HeapNumber>(
                            ContextCell::tagged_value(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    );
                    let new_number = HeapNumber::value(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                            new_value.internal_op_deref_const_1a7e3(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    );
                    if old_number == new_number && old_number != 0.0 {
                        return;
                    }
                }
                NotifyContextCellStateWillChange(cell, isolate);
                if Is_Smi_Object(new_value.internal_op_deref_const_1a7e3()) {
                    ContextCell::set_smi_value(
                        cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        Cast_Smi_Object_Tagged(
                            new_value.internal_op_deref_const_1a7e3(),
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                    ContextCell::set_state(
                        cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ContextCell::kSmi,
                    );
                } else if IsHeapNumber(new_value.internal_op_deref_const_1a7e3()) {
                    TransitionContextCellToUntagged(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                            new_value.internal_op_deref_const_1a7e3(),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        cell,
                    );
                    ContextCell::clear_tagged_value(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                } else {
                    Self::set(
                        context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        index,
                        new_value.internal_op_deref_const_1a7e3(),
                        UPDATE_WRITE_BARRIER,
                    );
                    ContextCell::clear_tagged_value(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                    ContextCell::set_state(
                        cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ContextCell::kDetached,
                    );
                }
                return;
            }
            ContextCell::kSmi => {
                if HeapObject::IsSmi_Object(new_value.internal_op_deref_const_1a7e3()) {
                    ContextCell::set_smi_value(
                        cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        Cast_Smi_Object_Tagged(
                            new_value.internal_op_deref_const_1a7e3(),
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                    ContextCell::set_state(
                        cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ContextCell::kSmi,
                    );
                } else {
                    NotifyContextCellStateWillChange(cell, isolate);
                    if IsHeapNumber(new_value.internal_op_deref_const_1a7e3()) {
                        TransitionContextCellToUntagged(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                                new_value.internal_op_deref_const_1a7e3(),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            cell,
                        );
                    } else {
                        Self::set(
                            context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            index,
                            new_value.internal_op_deref_const_1a7e3(),
                            UPDATE_WRITE_BARRIER,
                        );
                        ContextCell::set_state(
                            cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            ContextCell::kDetached,
                        );
                    }
                    ContextCell::clear_tagged_value(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                }
                return;
            }
            ContextCell::kInt32 => {
                if HeapObject::IsSmi_Object(new_value.internal_op_deref_const_1a7e3()) {
                    ContextCell::set_int32_value(
                        cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        Cast_Smi_Object_Tagged(
                            new_value.internal_op_deref_const_1a7e3(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .value(),
                    );
                    ContextCell::set_state(
                        cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ContextCell::kInt32,
                    );
                } else if IsHeapNumber(new_value.internal_op_deref_const_1a7e3()) {
                    let double_value = HeapNumber::value(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                            new_value.internal_op_deref_const_1a7e3(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    );
                    let mut int32_value = DoubleFitsInInt32(double_value);
                    if int32_value.__Cr_to_bool_const_b2e93() {
                        ContextCell::set_int32_value(
                            cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut int32_value),
                        );
                        ContextCell::set_state(
                            cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            ContextCell::kInt32,
                        );
                    } else {
                        NotifyContextCellStateWillChange(cell, isolate);
                        ContextCell::set_float64_value(
                            cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            double_value,
                        );
                        ContextCell::set_state(
                            cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            ContextCell::kFloat64,
                        );
                    }
                } else {
                    NotifyContextCellStateWillChange(cell, isolate);
                    Self::set(
                        context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        index,
                        new_value.internal_op_deref_const_1a7e3(),
                        UPDATE_WRITE_BARRIER,
                    );
                    ContextCell::set_state(
                        cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ContextCell::kDetached,
                    );
                }
                return;
            }
            ContextCell::kFloat64 => {
                if HeapObject::IsSmi_Object(new_value.internal_op_deref_const_1a7e3()) {
                    ContextCell::set_float64_value(
                        cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        Cast_Smi_Object_Tagged(
                            new_value.internal_op_deref_const_1a7e3(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .value() as f64,
                    );
                    ContextCell::set_state(
                        cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ContextCell::kFloat64,
                    );
                } else if IsHeapNumber(new_value.internal_op_deref_const_1a7e3()) {
                    ContextCell::set_float64_value(
                        cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        HeapNumber::value(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                                new_value.internal_op_deref_const_1a7e3(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        ),
                    );
                    ContextCell::set_state(
                        cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ContextCell::kFloat64,
                    );
                } else {
                    NotifyContextCellStateWillChange(cell, isolate);
                    Self::set(
                        context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        index,
                        new_value.internal_op_deref_const_1a7e3(),
                        UPDATE_WRITE_BARRIER,
                    );
                    ContextCell::set_state(
                        cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ContextCell::kDetached,
                    );
                }
                return;
            }
            ContextCell::kDetached => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl NativeContext {
    pub unsafe fn HasTemplateLiteralObject(
        this: *mut Self,
        array: internal_Tagged_c3d49<JSArray, Tagged_HeapObject>,
    ) -> bool {
        HeapObject::map(array.op_arrow() as *const HeapObject)
            .base
            .base
            .op_eq::<1>(Context::js_array_template_literal_object_map(this as *const Context).base.base)
    }
}

impl Context {
    pub unsafe fn ErrorMessageForCodeGenerationFromStrings(this: *mut Self) -> Handle<Object> {
        let isolate = Isolate::Current();
        let result = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            Self::error_message_for_code_gen_from_strings(this),
            isolate,
        );
        if !IsUndefined(result.internal_op_deref_const_2e33d()) {
            return result;
        }
        Handle::<Object>::new_T_172::<String_>(Factory::NewStringFromStaticChars::<57>(
            Isolate::factory(isolate),
            c"Code generation from strings disallowed for this context".as_ptr() as *const [i8; 57],
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn ErrorMessageForWasmCodeGeneration(this: *mut Self) -> DirectHandle<Object> {
        let isolate = Isolate::Current();
        let result =
            DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(Self::error_message_for_wasm_code_gen(this), isolate);
        if !IsUndefined(result.internal_op_deref_const_1a7e3()) {
            return result;
        }
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(Factory::NewStringFromStaticChars::<44>(
            Isolate::factory(isolate),
            c"Wasm code generation disallowed by embedder".as_ptr() as *const [i8; 44],
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn set_extension(this: *mut Self, object: Tagged_HeapObject, mode: WriteBarrierMode) {
        Self::set(this, Self::EXTENSION_INDEX as i32, Tagged_Object::new_TaggedImpl_1_usize(object.base), mode);
    }
}

impl NativeContext {
    pub unsafe fn ResetErrorsThrown(this: *mut Self) {
        Context::set_errors_thrown(this as *mut Context, Smi::FromInt(0));
    }

    pub unsafe fn IncrementErrorsThrown(this: *mut Self) {
        let previous_value = Context::errors_thrown(this as *const Context).value();
        Context::set_errors_thrown(this as *mut Context, Smi::FromInt(previous_value.wrapping_add(1)));
    }

    pub unsafe fn GetErrorsThrown(this: *mut Self) -> i32 { Context::errors_thrown(this as *const Context).value() }
}

pub type ContextLookupFlags = u32;
pub const FOLLOW_CONTEXT_CHAIN: ContextLookupFlags = 1 << 0;
pub const FOLLOW_PROTOTYPE_CHAIN: ContextLookupFlags = 1 << 1;
pub const DONT_FOLLOW_CHAINS: ContextLookupFlags = 0;
pub const FOLLOW_CHAINS: ContextLookupFlags = FOLLOW_CONTEXT_CHAIN | FOLLOW_PROTOTYPE_CHAIN;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Context {
    pub base: HeapObject,
    pub length_: TaggedMember_Smi,
    pub flexible_array_member_data_: [TaggedMember_Object; 0],
}

/// TODO(ishell): eventually migrate to the offset based access instead of
/// index-based.
/// The default context slot layout; indices are FixedArray slot indices.
pub type Context_Field = u32;
impl Context {
    /// TODO(shell): use offset-based approach for accessing common values.
    /// These slots are in all contexts.
    pub const SCOPE_INFO_INDEX: Context_Field = 0;
    pub const PREVIOUS_INDEX: Context_Field = 1;
    /// This slot only exists if ScopeInfo::HasContextExtensionSlot returns true.
    pub const EXTENSION_INDEX: Context_Field = 2;
    // These slots are only in native contexts.

    pub const GLOBAL_PROXY_INDEX: Context_Field = 3;
    // These slots are only in native contexts.

    pub const EMBEDDER_DATA_INDEX: Context_Field = 4;
    // These slots are only in native contexts.

    pub const CONTINUATION_PRESERVED_EMBEDDER_DATA_INDEX: Context_Field = 5;
    // These slots are only in native contexts.

    pub const GENERATOR_NEXT_INTERNAL: Context_Field = 6;
    // These slots are only in native contexts.

    pub const ASYNC_MODULE_EVALUATE_INTERNAL: Context_Field = 7;
    // These slots are only in native contexts.

    pub const REFLECT_APPLY_INDEX: Context_Field = 8;
    // These slots are only in native contexts.

    pub const REFLECT_CONSTRUCT_INDEX: Context_Field = 9;
    // These slots are only in native contexts.

    pub const PERFORM_PROMISE_THEN_INDEX: Context_Field = 10;
    // These slots are only in native contexts.

    pub const PROMISE_THEN_INDEX: Context_Field = 11;
    // These slots are only in native contexts.

    pub const PROMISE_RESOLVE_INDEX: Context_Field = 12;
    // These slots are only in native contexts.

    pub const FUNCTION_PROTOTYPE_APPLY_INDEX: Context_Field = 13;
    // These slots are only in native contexts.

    pub const UINT8_ARRAY_FUN_INDEX: Context_Field = 14;
    // These slots are only in native contexts.

    pub const INT8_ARRAY_FUN_INDEX: Context_Field = 15;
    // These slots are only in native contexts.

    pub const UINT16_ARRAY_FUN_INDEX: Context_Field = 16;
    // These slots are only in native contexts.

    pub const INT16_ARRAY_FUN_INDEX: Context_Field = 17;
    // These slots are only in native contexts.

    pub const UINT32_ARRAY_FUN_INDEX: Context_Field = 18;
    // These slots are only in native contexts.

    pub const INT32_ARRAY_FUN_INDEX: Context_Field = 19;
    // These slots are only in native contexts.

    pub const BIGUINT64_ARRAY_FUN_INDEX: Context_Field = 20;
    // These slots are only in native contexts.

    pub const BIGINT64_ARRAY_FUN_INDEX: Context_Field = 21;
    // These slots are only in native contexts.

    pub const UINT8_CLAMPED_ARRAY_FUN_INDEX: Context_Field = 22;
    // These slots are only in native contexts.

    pub const FLOAT32_ARRAY_FUN_INDEX: Context_Field = 23;
    // These slots are only in native contexts.

    pub const FLOAT64_ARRAY_FUN_INDEX: Context_Field = 24;
    // These slots are only in native contexts.

    pub const FLOAT16_ARRAY_FUN_INDEX: Context_Field = 25;
    // These slots are only in native contexts.

    pub const RAB_GSAB_UINT8_ARRAY_MAP_INDEX: Context_Field = 26;
    // These slots are only in native contexts.

    pub const RAB_GSAB_INT8_ARRAY_MAP_INDEX: Context_Field = 27;
    // These slots are only in native contexts.

    pub const RAB_GSAB_UINT16_ARRAY_MAP_INDEX: Context_Field = 28;
    // These slots are only in native contexts.

    pub const RAB_GSAB_INT16_ARRAY_MAP_INDEX: Context_Field = 29;
    // These slots are only in native contexts.

    pub const RAB_GSAB_UINT32_ARRAY_MAP_INDEX: Context_Field = 30;
    // These slots are only in native contexts.

    pub const RAB_GSAB_INT32_ARRAY_MAP_INDEX: Context_Field = 31;
    // These slots are only in native contexts.

    pub const RAB_GSAB_BIGUINT64_ARRAY_MAP_INDEX: Context_Field = 32;
    // These slots are only in native contexts.

    pub const RAB_GSAB_BIGINT64_ARRAY_MAP_INDEX: Context_Field = 33;
    // These slots are only in native contexts.

    pub const RAB_GSAB_UINT8_CLAMPED_ARRAY_MAP_INDEX: Context_Field = 34;
    // These slots are only in native contexts.

    pub const RAB_GSAB_FLOAT32_ARRAY_MAP_INDEX: Context_Field = 35;
    // These slots are only in native contexts.

    pub const RAB_GSAB_FLOAT64_ARRAY_MAP_INDEX: Context_Field = 36;
    // These slots are only in native contexts.

    pub const RAB_GSAB_FLOAT16_ARRAY_MAP_INDEX: Context_Field = 37;
    // These slots are only in native contexts.

    pub const ABSTRACT_MODULE_SOURCE_FUNCTION_INDEX: Context_Field = 38;
    // These slots are only in native contexts.

    pub const ABSTRACT_MODULE_SOURCE_PROTOTYPE_INDEX: Context_Field = 39;
    // These slots are only in native contexts.

    pub const ACCESSOR_PROPERTY_DESCRIPTOR_MAP_INDEX: Context_Field = 40;
    // These slots are only in native contexts.

    pub const ALLOW_CODE_GEN_FROM_STRINGS_INDEX: Context_Field = 41;
    // These slots are only in native contexts.

    pub const ARRAY_BUFFER_FUN_INDEX: Context_Field = 42;
    // These slots are only in native contexts.

    pub const ARRAY_BUFFER_MAP_INDEX: Context_Field = 43;
    // These slots are only in native contexts.

    pub const ARRAY_BUFFER_NOINIT_FUN_INDEX: Context_Field = 44;
    // These slots are only in native contexts.

    pub const ARRAY_FUNCTION_INDEX: Context_Field = 45;
    // These slots are only in native contexts.

    pub const ARRAY_JOIN_STACK_INDEX: Context_Field = 46;
    // These slots are only in native contexts.

    pub const ARRAY_FROM_ASYNC_INDEX: Context_Field = 47;
    // These slots are only in native contexts.

    pub const ASYNC_FROM_SYNC_ITERATOR_MAP_INDEX: Context_Field = 48;
    // These slots are only in native contexts.

    pub const ASYNC_FUNCTION_FUNCTION_INDEX: Context_Field = 49;
    // These slots are only in native contexts.

    pub const ASYNC_FUNCTION_OBJECT_MAP_INDEX: Context_Field = 50;
    // These slots are only in native contexts.

    pub const ASYNC_GENERATOR_FUNCTION_FUNCTION_INDEX: Context_Field = 51;
    // These slots are only in native contexts.

    pub const BIGINT_FUNCTION_INDEX: Context_Field = 52;
    // These slots are only in native contexts.

    pub const BOOLEAN_FUNCTION_INDEX: Context_Field = 53;
    // These slots are only in native contexts.

    pub const BOUND_FUNCTION_WITH_CONSTRUCTOR_MAP_INDEX: Context_Field = 54;
    // These slots are only in native contexts.

    pub const BOUND_FUNCTION_WITHOUT_CONSTRUCTOR_MAP_INDEX: Context_Field = 55;
    // These slots are only in native contexts.

    pub const CALL_AS_CONSTRUCTOR_DELEGATE_INDEX: Context_Field = 56;
    // These slots are only in native contexts.

    pub const CALL_AS_FUNCTION_DELEGATE_INDEX: Context_Field = 57;
    // These slots are only in native contexts.

    pub const CALLSITE_FUNCTION_INDEX: Context_Field = 58;
    // These slots are only in native contexts.

    pub const CONTEXT_EXTENSION_FUNCTION_INDEX: Context_Field = 59;
    // These slots are only in native contexts.

    pub const DATA_PROPERTY_DESCRIPTOR_MAP_INDEX: Context_Field = 60;
    // These slots are only in native contexts.

    pub const DATA_VIEW_FUN_INDEX: Context_Field = 61;
    // These slots are only in native contexts.

    pub const DATE_FUNCTION_INDEX: Context_Field = 62;
    // These slots are only in native contexts.

    pub const DEBUG_CONTEXT_ID_INDEX: Context_Field = 63;
    // These slots are only in native contexts.

    pub const EMPTY_FUNCTION_INDEX: Context_Field = 64;
    // These slots are only in native contexts.

    pub const ERROR_MESSAGE_FOR_CODE_GEN_FROM_STRINGS_INDEX: Context_Field = 65;
    // These slots are only in native contexts.

    pub const ERROR_MESSAGE_FOR_WASM_CODE_GEN_INDEX: Context_Field = 66;
    // These slots are only in native contexts.

    pub const ERRORS_THROWN_INDEX: Context_Field = 67;
    // These slots are only in native contexts.

    pub const EXTRAS_BINDING_OBJECT_INDEX: Context_Field = 68;
    // These slots are only in native contexts.

    pub const FAST_ALIASED_ARGUMENTS_MAP_INDEX: Context_Field = 69;
    // These slots are only in native contexts.

    pub const FAST_TEMPLATE_INSTANTIATIONS_CACHE_INDEX: Context_Field = 70;
    // These slots are only in native contexts.

    pub const FUNCTION_FUNCTION_INDEX: Context_Field = 71;
    // These slots are only in native contexts.

    pub const FUNCTION_PROTOTYPE_INDEX: Context_Field = 72;
    // These slots are only in native contexts.

    pub const GENERATOR_FUNCTION_FUNCTION_INDEX: Context_Field = 73;
    // These slots are only in native contexts.

    pub const GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX: Context_Field = 74;
    // These slots are only in native contexts.

    pub const ASYNC_GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX: Context_Field = 75;
    // These slots are only in native contexts.

    pub const INITIAL_ARRAY_ITERATOR_MAP_INDEX: Context_Field = 76;
    // These slots are only in native contexts.

    pub const INITIAL_ARRAY_ITERATOR_PROTOTYPE_INDEX: Context_Field = 77;
    // These slots are only in native contexts.

    pub const INITIAL_ARRAY_PROTOTYPE_INDEX: Context_Field = 78;
    // These slots are only in native contexts.

    pub const INITIAL_ERROR_PROTOTYPE_INDEX: Context_Field = 79;
    // These slots are only in native contexts.

    pub const INITIAL_GENERATOR_PROTOTYPE_INDEX: Context_Field = 80;
    // These slots are only in native contexts.

    pub const INITIAL_ASYNC_ITERATOR_PROTOTYPE_INDEX: Context_Field = 81;
    // These slots are only in native contexts.

    pub const INITIAL_ASYNC_GENERATOR_PROTOTYPE_INDEX: Context_Field = 82;
    // These slots are only in native contexts.

    pub const INITIAL_ITERATOR_FUNCTION_INDEX: Context_Field = 83;
    // These slots are only in native contexts.

    pub const INITIAL_ITERATOR_HELPER_PROTOTYPE_INDEX: Context_Field = 84;
    // These slots are only in native contexts.

    pub const INITIAL_ITERATOR_PROTOTYPE_INDEX: Context_Field = 85;
    // These slots are only in native contexts.

    pub const INITIAL_DISPOSABLE_STACK_PROTOTYPE_INDEX: Context_Field = 86;
    // These slots are only in native contexts.

    pub const INITIAL_MAP_ITERATOR_PROTOTYPE_INDEX: Context_Field = 87;
    // These slots are only in native contexts.

    pub const INITIAL_MAP_PROTOTYPE_MAP_INDEX: Context_Field = 88;
    // These slots are only in native contexts.

    pub const INITIAL_OBJECT_PROTOTYPE_INDEX: Context_Field = 89;
    // These slots are only in native contexts.

    pub const INITIAL_SET_ITERATOR_PROTOTYPE_INDEX: Context_Field = 90;
    // These slots are only in native contexts.

    pub const INITIAL_SET_PROTOTYPE_INDEX: Context_Field = 91;
    // These slots are only in native contexts.

    pub const INITIAL_SET_PROTOTYPE_MAP_INDEX: Context_Field = 92;
    // These slots are only in native contexts.

    pub const INITIAL_STRING_ITERATOR_MAP_INDEX: Context_Field = 93;
    // These slots are only in native contexts.

    pub const INITIAL_STRING_ITERATOR_PROTOTYPE_INDEX: Context_Field = 94;
    // These slots are only in native contexts.

    pub const INITIAL_STRING_PROTOTYPE_INDEX: Context_Field = 95;
    // These slots are only in native contexts.

    pub const INITIAL_WEAKMAP_PROTOTYPE_MAP_INDEX: Context_Field = 96;
    // These slots are only in native contexts.

    pub const INITIAL_WEAKSET_PROTOTYPE_MAP_INDEX: Context_Field = 97;
    // These slots are only in native contexts.

    pub const INTL_COLLATOR_FUNCTION_INDEX: Context_Field = 98;
    // These slots are only in native contexts.

    pub const INTL_DATE_TIME_FORMAT_FUNCTION_INDEX: Context_Field = 99;
    // These slots are only in native contexts.

    pub const INTL_DISPLAY_NAMES_FUNCTION_INDEX: Context_Field = 100;
    // These slots are only in native contexts.

    pub const INTL_DURATION_FORMAT_FUNCTION_INDEX: Context_Field = 101;
    // These slots are only in native contexts.

    pub const INTL_NUMBER_FORMAT_FUNCTION_INDEX: Context_Field = 102;
    // These slots are only in native contexts.

    pub const INTL_LOCALE_FUNCTION_INDEX: Context_Field = 103;
    // These slots are only in native contexts.

    pub const INTL_LIST_FORMAT_FUNCTION_INDEX: Context_Field = 104;
    // These slots are only in native contexts.

    pub const INTL_PLURAL_RULES_FUNCTION_INDEX: Context_Field = 105;
    // These slots are only in native contexts.

    pub const INTL_RELATIVE_TIME_FORMAT_FUNCTION_INDEX: Context_Field = 106;
    // These slots are only in native contexts.

    pub const INTL_SEGMENTER_FUNCTION_INDEX: Context_Field = 107;
    // These slots are only in native contexts.

    pub const INTL_SEGMENTS_MAP_INDEX: Context_Field = 108;
    // These slots are only in native contexts.

    pub const INTL_SEGMENT_DATA_OBJECT_MAP_INDEX: Context_Field = 109;
    // These slots are only in native contexts.

    pub const INTL_SEGMENT_DATA_OBJECT_WORDLIKE_MAP_INDEX: Context_Field = 110;
    // These slots are only in native contexts.

    pub const INTL_SEGMENT_ITERATOR_MAP_INDEX: Context_Field = 111;
    // These slots are only in native contexts.

    pub const ITERATOR_FILTER_HELPER_MAP_INDEX: Context_Field = 112;
    // These slots are only in native contexts.

    pub const ITERATOR_MAP_HELPER_MAP_INDEX: Context_Field = 113;
    // These slots are only in native contexts.

    pub const ITERATOR_TAKE_HELPER_MAP_INDEX: Context_Field = 114;
    // These slots are only in native contexts.

    pub const ITERATOR_DROP_HELPER_MAP_INDEX: Context_Field = 115;
    // These slots are only in native contexts.

    pub const ITERATOR_FLAT_MAP_HELPER_MAP_INDEX: Context_Field = 116;
    // These slots are only in native contexts.

    pub const ITERATOR_CONCAT_HELPER_MAP_INDEX: Context_Field = 117;
    // These slots are only in native contexts.

    pub const ITERATOR_ZIP_HELPER_MAP_INDEX: Context_Field = 118;
    // These slots are only in native contexts.

    pub const ITERATOR_ZIP_KEYED_HELPER_MAP_INDEX: Context_Field = 119;
    // These slots are only in native contexts.

    pub const ITERATOR_FUNCTION_INDEX: Context_Field = 120;
    // These slots are only in native contexts.

    pub const VALID_ITERATOR_WRAPPER_MAP_INDEX: Context_Field = 121;
    // These slots are only in native contexts.

    pub const ITERATOR_RESULT_MAP_INDEX: Context_Field = 122;
    // These slots are only in native contexts.

    pub const JS_ARRAY_PACKED_SMI_ELEMENTS_MAP_INDEX: Context_Field = 123;
    // These slots are only in native contexts.

    pub const JS_ARRAY_HOLEY_SMI_ELEMENTS_MAP_INDEX: Context_Field = 124;
    // These slots are only in native contexts.

    pub const JS_ARRAY_PACKED_ELEMENTS_MAP_INDEX: Context_Field = 125;
    // These slots are only in native contexts.

    pub const JS_ARRAY_HOLEY_ELEMENTS_MAP_INDEX: Context_Field = 126;
    // These slots are only in native contexts.

    pub const JS_ARRAY_PACKED_DOUBLE_ELEMENTS_MAP_INDEX: Context_Field = 127;
    // These slots are only in native contexts.

    pub const JS_ARRAY_HOLEY_DOUBLE_ELEMENTS_MAP_INDEX: Context_Field = 128;
    // These slots are only in native contexts.

    pub const JS_ARRAY_TEMPLATE_LITERAL_OBJECT_MAP: Context_Field = 129;
    // These slots are only in native contexts.

    pub const JS_DISPOSABLE_STACK_FUNCTION_INDEX: Context_Field = 130;
    // These slots are only in native contexts.

    pub const JS_ASYNC_DISPOSABLE_STACK_FUNCTION_INDEX: Context_Field = 131;
    // These slots are only in native contexts.

    pub const JS_DISPOSABLE_STACK_MAP_INDEX: Context_Field = 132;
    // These slots are only in native contexts.

    pub const JS_MAP_FUN_INDEX: Context_Field = 133;
    // These slots are only in native contexts.

    pub const JS_MAP_MAP_INDEX: Context_Field = 134;
    // These slots are only in native contexts.

    pub const JS_MODULE_NAMESPACE_MAP: Context_Field = 135;
    // These slots are only in native contexts.

    pub const JS_DEFERRED_MODULE_NAMESPACE_MAP: Context_Field = 136;
    // These slots are only in native contexts.

    pub const JS_RAW_JSON_MAP: Context_Field = 137;
    // These slots are only in native contexts.

    pub const JS_SET_FUN_INDEX: Context_Field = 138;
    // These slots are only in native contexts.

    pub const JS_SET_MAP_INDEX: Context_Field = 139;
    // These slots are only in native contexts.

    pub const JS_WEAK_MAP_FUN_INDEX: Context_Field = 140;
    // These slots are only in native contexts.

    pub const JS_WEAK_SET_FUN_INDEX: Context_Field = 141;
    // These slots are only in native contexts.

    pub const JS_WEAK_REF_FUNCTION_INDEX: Context_Field = 142;
    // These slots are only in native contexts.

    pub const JS_FINALIZATION_REGISTRY_FUNCTION_INDEX: Context_Field = 143;
    // These slots are only in native contexts.

    pub const JSON_OBJECT: Context_Field = 144;
    // These slots are only in native contexts.

    pub const PROMISE_WITHRESOLVERS_RESULT_MAP_INDEX: Context_Field = 145;
    // These slots are only in native contexts.

    pub const META_MAP_INDEX: Context_Field = 146;
    // These slots are only in native contexts.

    pub const FUNCTION_CONTEXT_MAP_INDEX: Context_Field = 147;
    // These slots are only in native contexts.

    pub const MODULE_CONTEXT_MAP_INDEX: Context_Field = 148;
    // These slots are only in native contexts.

    pub const EVAL_CONTEXT_MAP_INDEX: Context_Field = 149;
    // These slots are only in native contexts.

    pub const SCRIPT_CONTEXT_MAP_INDEX: Context_Field = 150;
    // These slots are only in native contexts.

    pub const AWAIT_CONTEXT_MAP_INDEX: Context_Field = 151;
    // These slots are only in native contexts.

    pub const BLOCK_CONTEXT_MAP_INDEX: Context_Field = 152;
    // These slots are only in native contexts.

    pub const CATCH_CONTEXT_MAP_INDEX: Context_Field = 153;
    // These slots are only in native contexts.

    pub const WITH_CONTEXT_MAP_INDEX: Context_Field = 154;
    // These slots are only in native contexts.

    pub const DEBUG_EVALUATE_CONTEXT_MAP_INDEX: Context_Field = 155;
    // These slots are only in native contexts.

    pub const JS_RAB_GSAB_DATA_VIEW_MAP_INDEX: Context_Field = 156;
    // These slots are only in native contexts.

    pub const MAP_CACHE_INDEX: Context_Field = 157;
    // These slots are only in native contexts.

    pub const MAP_KEY_ITERATOR_MAP_INDEX: Context_Field = 158;
    // These slots are only in native contexts.

    pub const MAP_KEY_VALUE_ITERATOR_MAP_INDEX: Context_Field = 159;
    // These slots are only in native contexts.

    pub const MAP_VALUE_ITERATOR_MAP_INDEX: Context_Field = 160;
    // These slots are only in native contexts.

    pub const MATH_RANDOM_INDEX_INDEX: Context_Field = 161;
    // These slots are only in native contexts.

    pub const MATH_RANDOM_STATE_INDEX: Context_Field = 162;
    // These slots are only in native contexts.

    pub const MATH_RANDOM_CACHE_INDEX: Context_Field = 163;
    // These slots are only in native contexts.

    pub const NORMALIZED_MAP_CACHE_INDEX: Context_Field = 164;
    // These slots are only in native contexts.

    pub const NUMBER_FUNCTION_INDEX: Context_Field = 165;
    // These slots are only in native contexts.

    pub const OBJECT_FUNCTION_INDEX: Context_Field = 166;
    // These slots are only in native contexts.

    pub const OBJECT_FUNCTION_PROTOTYPE_INDEX: Context_Field = 167;
    // These slots are only in native contexts.

    pub const OBJECT_FUNCTION_PROTOTYPE_MAP_INDEX: Context_Field = 168;
    // These slots are only in native contexts.

    pub const PROMISE_HOOK_INIT_FUNCTION_INDEX: Context_Field = 169;
    // These slots are only in native contexts.

    pub const PROMISE_HOOK_BEFORE_FUNCTION_INDEX: Context_Field = 170;
    // These slots are only in native contexts.

    pub const PROMISE_HOOK_AFTER_FUNCTION_INDEX: Context_Field = 171;
    // These slots are only in native contexts.

    pub const PROMISE_HOOK_RESOLVE_FUNCTION_INDEX: Context_Field = 172;
    // These slots are only in native contexts.

    pub const PROXY_CALLABLE_MAP_INDEX: Context_Field = 173;
    // These slots are only in native contexts.

    pub const PROXY_CONSTRUCTOR_MAP_INDEX: Context_Field = 174;
    // These slots are only in native contexts.

    pub const PROXY_FUNCTION_INDEX: Context_Field = 175;
    // These slots are only in native contexts.

    pub const PROXY_MAP_INDEX: Context_Field = 176;
    // These slots are only in native contexts.

    pub const PROXY_REVOCABLE_RESULT_MAP_INDEX: Context_Field = 177;
    // These slots are only in native contexts.

    pub const PROMISE_PROTOTYPE_INDEX: Context_Field = 178;
    // These slots are only in native contexts.

    pub const RECORDER_CONTEXT_ID: Context_Field = 179;
    // These slots are only in native contexts.

    pub const REGEXP_EXEC_FUNCTION_INDEX: Context_Field = 180;
    // These slots are only in native contexts.

    pub const REGEXP_FUNCTION_INDEX: Context_Field = 181;
    // These slots are only in native contexts.

    pub const REGEXP_LAST_MATCH_INFO_INDEX: Context_Field = 182;
    // These slots are only in native contexts.

    pub const REGEXP_MATCH_ALL_FUNCTION_INDEX: Context_Field = 183;
    // These slots are only in native contexts.

    pub const REGEXP_MATCH_FUNCTION_INDEX: Context_Field = 184;
    // These slots are only in native contexts.

    pub const REGEXP_PROTOTYPE_INDEX: Context_Field = 185;
    // These slots are only in native contexts.

    pub const REGEXP_PROTOTYPE_MAP_INDEX: Context_Field = 186;
    // These slots are only in native contexts.

    pub const REGEXP_REPLACE_FUNCTION_INDEX: Context_Field = 187;
    // These slots are only in native contexts.

    pub const REGEXP_RESULT_MAP_INDEX: Context_Field = 188;
    // These slots are only in native contexts.

    pub const REGEXP_RESULT_WITH_INDICES_MAP_INDEX: Context_Field = 189;
    // These slots are only in native contexts.

    pub const REGEXP_RESULT_INDICES_MAP_INDEX: Context_Field = 190;
    // These slots are only in native contexts.

    pub const REGEXP_SEARCH_FUNCTION_INDEX: Context_Field = 191;
    // These slots are only in native contexts.

    pub const REGEXP_SPLIT_FUNCTION_INDEX: Context_Field = 192;
    // These slots are only in native contexts.

    pub const INITIAL_REGEXP_STRING_ITERATOR_PROTOTYPE_MAP_INDEX: Context_Field = 193;
    // These slots are only in native contexts.

    pub const SCRIPT_CONTEXT_TABLE_INDEX: Context_Field = 194;
    // These slots are only in native contexts.

    pub const SCRIPT_EXECUTION_CALLBACK_INDEX: Context_Field = 195;
    // These slots are only in native contexts.

    pub const TEMPORAL_GET_EPOCH_NANOSECONDS_CALLBACK_INDEX: Context_Field = 196;
    // These slots are only in native contexts.

    pub const SECURITY_TOKEN_INDEX: Context_Field = 197;
    // These slots are only in native contexts.

    pub const SERIALIZED_OBJECTS: Context_Field = 198;
    // These slots are only in native contexts.

    pub const SET_VALUE_ITERATOR_MAP_INDEX: Context_Field = 199;
    // These slots are only in native contexts.

    pub const SET_KEY_VALUE_ITERATOR_MAP_INDEX: Context_Field = 200;
    // These slots are only in native contexts.

    pub const SHARED_ARRAY_BUFFER_FUN_INDEX: Context_Field = 201;
    // These slots are only in native contexts.

    pub const SLOPPY_ARGUMENTS_MAP_INDEX: Context_Field = 202;
    // These slots are only in native contexts.

    pub const SLOW_ALIASED_ARGUMENTS_MAP_INDEX: Context_Field = 203;
    // These slots are only in native contexts.

    pub const STRICT_ARGUMENTS_MAP_INDEX: Context_Field = 204;
    // These slots are only in native contexts.

    pub const SLOW_OBJECT_WITH_NULL_PROTOTYPE_MAP: Context_Field = 205;
    // These slots are only in native contexts.

    pub const SLOW_OBJECT_WITH_OBJECT_PROTOTYPE_MAP: Context_Field = 206;
    // These slots are only in native contexts.

    pub const SLOW_TEMPLATE_INSTANTIATIONS_CACHE_INDEX: Context_Field = 207;
    // These slots are only in native contexts.

    pub const ATOMICS_WAITASYNC_PROMISES: Context_Field = 208;
    // These slots are only in native contexts.

    pub const SET_UINT8_ARRAY_RESULT_MAP: Context_Field = 209;
    // These slots are only in native contexts.

    pub const WASM_DEBUG_MAPS: Context_Field = 210;
    // These slots are only in native contexts.

    pub const INITIAL_ARRAY_PROTOTYPE_VALIDITY_CELL_INDEX: Context_Field = 211;
    // These slots are only in native contexts.

    pub const FUNCTION_MAP_INDEX: Context_Field = 212;
    // These slots are only in native contexts.

    pub const FUNCTION_WITH_NAME_MAP_INDEX: Context_Field = 213;
    // These slots are only in native contexts.

    pub const FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX: Context_Field = 214;
    // These slots are only in native contexts.

    pub const METHOD_WITH_NAME_MAP_INDEX: Context_Field = 215;
    // These slots are only in native contexts.

    pub const FUNCTION_WITH_READONLY_PROTOTYPE_MAP_INDEX: Context_Field = 216;
    // These slots are only in native contexts.

    pub const ASYNC_FUNCTION_MAP_INDEX: Context_Field = 217;
    // These slots are only in native contexts.

    pub const ASYNC_FUNCTION_WITH_NAME_MAP_INDEX: Context_Field = 218;
    // These slots are only in native contexts.

    pub const GENERATOR_FUNCTION_MAP_INDEX: Context_Field = 219;
    // These slots are only in native contexts.

    pub const GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX: Context_Field = 220;
    // These slots are only in native contexts.

    pub const ASYNC_GENERATOR_FUNCTION_MAP_INDEX: Context_Field = 221;
    // These slots are only in native contexts.

    pub const ASYNC_GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX: Context_Field = 222;
    // These slots are only in native contexts.

    pub const CLASS_FUNCTION_MAP_INDEX: Context_Field = 223;
    // These slots are only in native contexts.

    pub const STRING_FUNCTION_INDEX: Context_Field = 224;
    // These slots are only in native contexts.

    pub const STRING_FUNCTION_PROTOTYPE_MAP_INDEX: Context_Field = 225;
    // These slots are only in native contexts.

    pub const SYMBOL_FUNCTION_INDEX: Context_Field = 226;
    // These slots are only in native contexts.

    pub const IS_WASM_JS_INSTALLED_INDEX: Context_Field = 227;
    // These slots are only in native contexts.

    pub const IS_WASM_JSPI_INSTALLED_INDEX: Context_Field = 228;
    // These slots are only in native contexts.

    pub const WASM_WEBASSEMBLY_OBJECT_INDEX: Context_Field = 229;
    // These slots are only in native contexts.

    pub const WASM_EXPORTED_FUNCTION_MAP_INDEX: Context_Field = 230;
    // These slots are only in native contexts.

    pub const WASM_TAG_CONSTRUCTOR_INDEX: Context_Field = 231;
    // These slots are only in native contexts.

    pub const WASM_EXCEPTION_CONSTRUCTOR_INDEX: Context_Field = 232;
    // These slots are only in native contexts.

    pub const WASM_GLOBAL_CONSTRUCTOR_INDEX: Context_Field = 233;
    // These slots are only in native contexts.

    pub const WASM_INSTANCE_CONSTRUCTOR_INDEX: Context_Field = 234;
    // These slots are only in native contexts.

    pub const WASM_JS_TAG_INDEX: Context_Field = 235;
    // These slots are only in native contexts.

    pub const WASM_MEMORY_CONSTRUCTOR_INDEX: Context_Field = 236;
    // These slots are only in native contexts.

    pub const WASM_MODULE_CONSTRUCTOR_INDEX: Context_Field = 237;
    // These slots are only in native contexts.

    pub const WASM_TABLE_CONSTRUCTOR_INDEX: Context_Field = 238;
    // These slots are only in native contexts.

    pub const WASM_SUSPENDING_CONSTRUCTOR_INDEX: Context_Field = 239;
    // These slots are only in native contexts.

    pub const WASM_SUSPENDER_CONSTRUCTOR_INDEX: Context_Field = 240;
    // These slots are only in native contexts.

    pub const WASM_SUSPENDING_MAP: Context_Field = 241;
    // These slots are only in native contexts.

    pub const WASM_SUSPENDING_PROTOTYPE: Context_Field = 242;
    // These slots are only in native contexts.

    pub const WASM_MEMORY_MAP_DESCRIPTOR_TEMPLATE_INDEX: Context_Field = 243;
    // These slots are only in native contexts.

    pub const WASM_MEMORY_MAP_DESCRIPTOR_CONSTRUCTOR_INDEX: Context_Field = 244;
    // These slots are only in native contexts.

    pub const TEMPLATE_WEAKMAP_INDEX: Context_Field = 245;
    // These slots are only in native contexts.

    pub const TYPED_ARRAY_FUN_INDEX: Context_Field = 246;
    // These slots are only in native contexts.

    pub const TYPED_ARRAY_PROTOTYPE_INDEX: Context_Field = 247;
    // These slots are only in native contexts.

    pub const ARRAY_ENTRIES_ITERATOR_INDEX: Context_Field = 248;
    // These slots are only in native contexts.

    pub const ARRAY_FOR_EACH_ITERATOR_INDEX: Context_Field = 249;
    // These slots are only in native contexts.

    pub const ARRAY_KEYS_ITERATOR_INDEX: Context_Field = 250;
    // These slots are only in native contexts.

    pub const ARRAY_VALUES_ITERATOR_INDEX: Context_Field = 251;
    // These slots are only in native contexts.

    pub const ERROR_FUNCTION_INDEX: Context_Field = 252;
    // These slots are only in native contexts.

    pub const ERROR_TO_STRING: Context_Field = 253;
    // These slots are only in native contexts.

    pub const EVAL_ERROR_FUNCTION_INDEX: Context_Field = 254;
    // These slots are only in native contexts.

    pub const AGGREGATE_ERROR_FUNCTION_INDEX: Context_Field = 255;
    // These slots are only in native contexts.

    pub const GLOBAL_EVAL_FUN_INDEX: Context_Field = 256;
    // These slots are only in native contexts.

    pub const GLOBAL_PARSE_FLOAT_FUN_INDEX: Context_Field = 257;
    // These slots are only in native contexts.

    pub const GLOBAL_PARSE_INT_FUN_INDEX: Context_Field = 258;
    // These slots are only in native contexts.

    pub const GLOBAL_PROXY_FUNCTION_INDEX: Context_Field = 259;
    // These slots are only in native contexts.

    pub const MAP_DELETE_INDEX: Context_Field = 260;
    // These slots are only in native contexts.

    pub const MAP_GET_INDEX: Context_Field = 261;
    // These slots are only in native contexts.

    pub const MAP_HAS_INDEX: Context_Field = 262;
    // These slots are only in native contexts.

    pub const MAP_SET_INDEX: Context_Field = 263;
    // These slots are only in native contexts.

    pub const FUNCTION_HAS_INSTANCE_INDEX: Context_Field = 264;
    // These slots are only in native contexts.

    pub const FUNCTION_TO_STRING_INDEX: Context_Field = 265;
    // These slots are only in native contexts.

    pub const OBJECT_TO_STRING: Context_Field = 266;
    // These slots are only in native contexts.

    pub const OBJECT_VALUE_OF_FUNCTION_INDEX: Context_Field = 267;
    // These slots are only in native contexts.

    pub const PROMISE_ALL_INDEX: Context_Field = 268;
    // These slots are only in native contexts.

    pub const PROMISE_ALL_SETTLED_INDEX: Context_Field = 269;
    // These slots are only in native contexts.

    pub const PROMISE_ANY_INDEX: Context_Field = 270;
    // These slots are only in native contexts.

    pub const PROMISE_FUNCTION_INDEX: Context_Field = 271;
    // These slots are only in native contexts.

    pub const RANGE_ERROR_FUNCTION_INDEX: Context_Field = 272;
    // These slots are only in native contexts.

    pub const REFERENCE_ERROR_FUNCTION_INDEX: Context_Field = 273;
    // These slots are only in native contexts.

    pub const SET_ADD_INDEX: Context_Field = 274;
    // These slots are only in native contexts.

    pub const SET_DELETE_INDEX: Context_Field = 275;
    // These slots are only in native contexts.

    pub const SET_HAS_INDEX: Context_Field = 276;
    // These slots are only in native contexts.

    pub const SHADOW_REALM_IMPORT_VALUE_REJECTED_INDEX: Context_Field = 277;
    // These slots are only in native contexts.

    pub const SUPPRESSED_ERROR_FUNCTION_INDEX: Context_Field = 278;
    // These slots are only in native contexts.

    pub const SYNTAX_ERROR_FUNCTION_INDEX: Context_Field = 279;
    // These slots are only in native contexts.

    pub const TYPE_ERROR_FUNCTION_INDEX: Context_Field = 280;
    // These slots are only in native contexts.

    pub const URI_ERROR_FUNCTION_INDEX: Context_Field = 281;
    // These slots are only in native contexts.

    pub const WASM_COMPILE_ERROR_FUNCTION_INDEX: Context_Field = 282;
    // These slots are only in native contexts.

    pub const WASM_LINK_ERROR_FUNCTION_INDEX: Context_Field = 283;
    // These slots are only in native contexts.

    pub const WASM_SUSPEND_ERROR_FUNCTION_INDEX: Context_Field = 284;
    // These slots are only in native contexts.

    pub const WASM_RUNTIME_ERROR_FUNCTION_INDEX: Context_Field = 285;
    // These slots are only in native contexts.

    pub const WEAKMAP_SET_INDEX: Context_Field = 286;
    // These slots are only in native contexts.

    pub const WEAKMAP_GET_INDEX: Context_Field = 287;
    // These slots are only in native contexts.

    pub const WEAKMAP_DELETE_INDEX: Context_Field = 288;
    // These slots are only in native contexts.

    pub const WEAKSET_ADD_INDEX: Context_Field = 289;
    // These slots are only in native contexts.

    pub const WRAPPED_FUNCTION_MAP_INDEX: Context_Field = 290;
    // These slots are only in native contexts.

    pub const RETAINED_MAPS: Context_Field = 291;
    // These slots are only in native contexts.

    pub const JS_TEMPORAL_DURATION_FUNCTION_INDEX: Context_Field = 292;
    // These slots are only in native contexts.

    pub const JS_TEMPORAL_INSTANT_FUNCTION_INDEX: Context_Field = 293;
    // These slots are only in native contexts.

    pub const JS_TEMPORAL_PLAIN_DATE_FUNCTION_INDEX: Context_Field = 294;
    // These slots are only in native contexts.

    pub const JS_TEMPORAL_PLAIN_DATE_TIME_FUNCTION_INDEX: Context_Field = 295;
    // These slots are only in native contexts.

    pub const JS_TEMPORAL_PLAIN_MONTH_DAY_FUNCTION_INDEX: Context_Field = 296;
    // These slots are only in native contexts.

    pub const JS_TEMPORAL_PLAIN_TIME_FUNCTION_INDEX: Context_Field = 297;
    // These slots are only in native contexts.

    pub const JS_TEMPORAL_PLAIN_YEAR_MONTH_FUNCTION_INDEX: Context_Field = 298;
    // These slots are only in native contexts.

    pub const JS_TEMPORAL_TIME_ZONE_FUNCTION_INDEX: Context_Field = 299;
    // These slots are only in native contexts.

    pub const JS_TEMPORAL_ZONED_DATE_TIME_FUNCTION_INDEX: Context_Field = 300;
    // These slots are only in native contexts.

    pub const TEMPORAL_OBJECT_INDEX: Context_Field = 301;
    /// Properties from here are treated as weak references by the full GC.
    /// Scavenge treats them as strong references.
    /// Weak.
    pub const NEXT_CONTEXT_LINK: Context_Field = 302;
    /// Total number of slots.
    pub const NATIVE_CONTEXT_SLOTS: Context_Field = 303;
    pub const FIRST_WEAK_SLOT: Context_Field = Context::NEXT_CONTEXT_LINK;
    pub const FIRST_JS_ARRAY_MAP_SLOT: Context_Field = Context::JS_ARRAY_PACKED_SMI_ELEMENTS_MAP_INDEX;
    /// TODO(shell): Remove, once it becomes zero
    pub const MIN_CONTEXT_SLOTS: Context_Field = Context::EXTENSION_INDEX;
    pub const MIN_CONTEXT_EXTENDED_SLOTS: Context_Field = (Context::EXTENSION_INDEX as i32 + 1) as u32;
    /// This slot holds the thrown value in catch contexts.
    pub const THROWN_OBJECT_INDEX: Context_Field = Context::MIN_CONTEXT_SLOTS;
    /// These slots hold values in debug evaluate contexts.
    pub const WRAPPED_CONTEXT_INDEX: Context_Field = Context::MIN_CONTEXT_EXTENDED_SLOTS;

    /// A region of native context entries containing maps for functions created
    /// by Builtin::kFastNewClosure.
    pub const FIRST_FUNCTION_MAP_INDEX: i32 = Self::FUNCTION_MAP_INDEX as i32;

    pub const FIRST_FIXED_TYPED_ARRAY_FUN_INDEX: i32 = Self::UINT8_ARRAY_FUN_INDEX as i32;

    pub const FIRST_RAB_GSAB_TYPED_ARRAY_MAP_INDEX: i32 = Self::RAB_GSAB_UINT8_ARRAY_MAP_INDEX as i32;

    pub const kNoContext: i32 = 0;

    #[inline]
    pub unsafe fn ArrayMapIndex(elements_kind: ElementsKind) -> i32 {
        (elements_kind as i32).wrapping_add(Self::FIRST_JS_ARRAY_MAP_SLOT as i32)
    }

    pub const kNotFound: i32 = -1;

    #[inline]
    pub unsafe fn OffsetOfDataStart_Context() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn elements_const(this: *const Self) -> *const [TaggedMember_Object; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn elements(this: *mut Self) -> *mut [TaggedMember_Object; 0] {
        &raw mut (*this).flexible_array_member_data_
    }

    pub const kElementsOffset: i32 = 8;

    pub const kScopeInfoOffset: i32 = Self::kElementsOffset;

    pub const kPreviousOffset: i32 = Self::kScopeInfoOffset + kTaggedSize;

    pub const kTodoHeaderSize: i32 = Self::kPreviousOffset + kTaggedSize;

    pub const kExtensionOffset: i32 = Self::kTodoHeaderSize;

    pub const kExtensionSize: i32 =
        (Self::MIN_CONTEXT_EXTENDED_SLOTS as i32 - Self::MIN_CONTEXT_SLOTS as i32) * kTaggedSize;

    pub const kExtendedHeaderSize: i32 = Self::kTodoHeaderSize + Self::kExtensionSize;

    /// Garbage collection support.
    #[inline]
    pub unsafe fn SizeFor(length: i32) -> i32 { Self::kElementsOffset.wrapping_add(length.wrapping_mul(kTaggedSize)) }

    /// Code Generation support.
    /// Offset of the element from the beginning of object.
    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 { Self::SizeFor(index) }

    /// Offset of the element from the heap object pointer.
    #[inline]
    pub unsafe fn SlotOffset(index: i32) -> i32 { Self::OffsetOfElementAt(index).wrapping_sub(kHeapObjectTag) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitContext {
    pub base: Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockContext {
    pub base: Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CatchContext {
    pub base: Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugEvaluateContext {
    pub base: Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvalContext {
    pub base: Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleContext {
    pub base: Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContext {
    pub base: Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContext {
    pub base: Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionContext {
    pub base: Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContext {
    pub base: Context,
}

impl NativeContext {
    /// [microtask_queue]: pointer to the MicrotaskQueue object.
    pub const kMicrotaskQueueSlotSize: i32 = kCppHeapPointerSlotSize;
}

pub type NativeContext_Enum = u32;
impl NativeContext {
    pub const NATIVE_CONTEXT_FIELDS_DEF_StartOffset: NativeContext_Enum = (Context::kExtendedHeaderSize - 1) as u32;
    pub const kStartOfNativeContextFieldsOffset: NativeContext_Enum = 20;
    pub const kStartOfNativeContextFieldsOffsetEnd: NativeContext_Enum =
        (NativeContext::kStartOfNativeContextFieldsOffset as i32
            + (Context::FIRST_WEAK_SLOT as i32 - Context::MIN_CONTEXT_EXTENDED_SLOTS as i32) * kTaggedSize
            - 1) as u32;
    pub const kEndOfStrongFieldsOffset: NativeContext_Enum = 1216;
    pub const kEndOfStrongFieldsOffsetEnd: NativeContext_Enum =
        (NativeContext::kEndOfStrongFieldsOffset as i32 + 0 - 1) as u32;
    pub const kStartOfWeakFieldsOffset: NativeContext_Enum = 1216;
    pub const kStartOfWeakFieldsOffsetEnd: NativeContext_Enum = (NativeContext::kStartOfWeakFieldsOffset as i32
        + (Context::NATIVE_CONTEXT_SLOTS as i32 - Context::FIRST_WEAK_SLOT as i32) * kTaggedSize
        - 1) as u32;
    pub const kEndOfWeakFieldsOffset: NativeContext_Enum = 1220;
    pub const kEndOfWeakFieldsOffsetEnd: NativeContext_Enum =
        (NativeContext::kEndOfWeakFieldsOffset as i32 + 0 - 1) as u32;
    pub const kEndOfNativeContextFieldsOffset: NativeContext_Enum = 1220;
    pub const kEndOfNativeContextFieldsOffsetEnd: NativeContext_Enum =
        (NativeContext::kEndOfNativeContextFieldsOffset as i32 + 0 - 1) as u32;
    pub const kEndOfTaggedFieldsOffset: NativeContext_Enum = 1220;
    pub const kEndOfTaggedFieldsOffsetEnd: NativeContext_Enum =
        (NativeContext::kEndOfTaggedFieldsOffset as i32 + 0 - 1) as u32;
    pub const kMicrotaskQueueOffset: NativeContext_Enum = 1220;
    pub const kMicrotaskQueueOffsetEnd: NativeContext_Enum =
        (NativeContext::kMicrotaskQueueOffset as i32 + NativeContext::kMicrotaskQueueSlotSize - 1) as u32;
    pub const kSize: NativeContext_Enum = 1224;
    pub const kSizeEnd: NativeContext_Enum = (NativeContext::kSize as i32 + 0 - 1) as u32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTable {
    pub base: TaggedArrayBase_442b,
    pub capacity_: u32,
    pub length_: u32,
    pub names_to_context_index_: TaggedMember_NameToIndexHashTable,
    pub flexible_array_member_data_: [TaggedMember_Context; 0],
}

impl ScriptContextTable {
    pub const kMapRootIndex: RootIndex = root_index::kScriptContextTableMap;

    #[inline]
    pub unsafe fn OffsetOfDataStart_ScriptContextTable() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember_Context; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember_Context; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextCell {
    pub base: HeapObject,
    pub tagged_value_: TaggedMember_JSAny,
    pub dependent_code_: TaggedMember_DependentCode,
    pub state_: __Cr_atomic_d82f7<i32, __atomic_base_i32_0>,
    pub double_value_: UnalignedDoubleMember,
}

pub type ContextCell_State = i32;
impl ContextCell {
    pub const kConst: ContextCell_State = 0;
    pub const kSmi: ContextCell_State = 1;
    pub const kInt32: ContextCell_State = 2;
    pub const kFloat64: ContextCell_State = 3;
    /// The context cell is not attached to a context anymore.
    pub const kDetached: ContextCell_State = 4;
}
