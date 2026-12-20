// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/mkgrokdump/mkgrokdump.cc

use crate::imports::{fopen, stdout, strcmp};
use crate::include::libplatform::libplatform::{idle_task_support, in_process_stack_dumping, priority_mode};
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_platform::PageAllocator;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::common::globals::{CODE_SPACE, RO_SPACE, TRUSTED_SPACE, ToString_AllocationSpace};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_TracingController_f7ec3;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::heap::{Heap, PagedSpaceIterator};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{PagedSpace, PagedSpaceBase, PagedSpaceObjectIterator};
use crate::src::heap::read_only_heap::{ReadOnlyHeap, ReadOnlyHeapObjectIterator};
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::safepoint::{SafepointScope, kGlobalSafepointForSharedSpaceIsolate};
use crate::src::heap::spaces::Space;
use crate::src::libplatform::default_platform::NewDefaultPlatform;
use crate::src::objects::casting::Cast_Map_HeapObject_Tagged;
use crate::src::objects::heap_object::IsMap_Tagged_HeapObject;
use crate::src::objects::instance_type::{
    ACCESSOR_INFO_TYPE, ACCESSOR_PAIR_TYPE, ACCESS_CHECK_INFO_TYPE, ALIASED_ARGUMENTS_ENTRY_TYPE, ALLOCATION_SITE_TYPE,
    ARRAY_BOILERPLATE_DESCRIPTION_TYPE, ARRAY_LIST_TYPE, ASYNC_GENERATOR_REQUEST_TYPE, ASYNC_RESUME_TASK_TYPE,
    ATOM_REG_EXP_DATA_TYPE, AWAIT_CONTEXT_TYPE, BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE,
    BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE, BIG_INT_BASE_TYPE, BLOCK_CONTEXT_TYPE, BREAK_POINT_INFO_TYPE,
    BREAK_POINT_TYPE, BYTECODE_ARRAY_TYPE, BYTECODE_WRAPPER_TYPE, BYTE_ARRAY_TYPE, CALLABLE_TASK_TYPE,
    CALLBACK_TASK_TYPE, CALL_SITE_INFO_TYPE, CATCH_CONTEXT_TYPE, CELL_TYPE, CLASS_BOILERPLATE_TYPE,
    CLASS_POSITIONS_TYPE, CLOSURE_FEEDBACK_CELL_ARRAY_TYPE, CODE_TYPE, CODE_WRAPPER_TYPE, CONS_ONE_BYTE_STRING_TYPE,
    CONS_TWO_BYTE_STRING_TYPE, CONTEXT_CELL_TYPE, COVERAGE_INFO_TYPE, CPP_GCMANAGED_BASE_TYPE,
    CPP_HEAP_EXTERNAL_OBJECT_TYPE, DEBUG_EVALUATE_CONTEXT_TYPE, DEBUG_INFO_TYPE, DEBUG_SCRIPT_SCOPE_INFO_TYPE,
    DESCRIPTOR_ARRAY_TYPE, DICTIONARY_TEMPLATE_INFO_TYPE, DOUBLE_STRING_CACHE_TYPE, EMBEDDER_DATA_ARRAY_TYPE,
    ENUM_CACHE_TYPE, EPHEMERON_HASH_TABLE_TYPE, ERROR_STACK_DATA_TYPE, EVAL_CONTEXT_TYPE,
    EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE, EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE,
    EXTERNAL_ONE_BYTE_STRING_TYPE, EXTERNAL_TWO_BYTE_STRING_TYPE, FEEDBACK_CELL_TYPE, FEEDBACK_METADATA_TYPE,
    FEEDBACK_VECTOR_TYPE, FILLER_TYPE, FIXED_ARRAY_TYPE, FIXED_DOUBLE_ARRAY_TYPE, FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
    FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE, FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE, FOREIGN_TYPE,
    FOR_IN_ENUMERATOR_HOLDER_TYPE, FREE_SPACE_TYPE, FUNCTION_CONTEXT_TYPE, FUNCTION_TEMPLATE_INFO_TYPE,
    FUNCTION_TEMPLATE_RARE_DATA_TYPE, GLOBAL_DICTIONARY_TYPE, HASH_SEED_WRAPPER_TYPE, HASH_TABLE_TYPE,
    HEAP_NUMBER_TYPE, HOLE_TYPE, INSTRUCTION_STREAM_TYPE, INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
    INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE, INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE, INTERCEPTOR_INFO_TYPE,
    INTERNALIZED_ONE_BYTE_STRING_TYPE, INTERNALIZED_TWO_BYTE_STRING_TYPE, INTERPRETER_DATA_TYPE, IR_REG_EXP_DATA_TYPE,
    JS_API_OBJECT_TYPE, JS_ARGUMENTS_OBJECT_TYPE, JS_ARRAY_BUFFER_TYPE, JS_ARRAY_CONSTRUCTOR_TYPE,
    JS_ARRAY_ITERATOR_PROTOTYPE_TYPE, JS_ARRAY_ITERATOR_TYPE, JS_ARRAY_TYPE, JS_ASYNC_DISPOSABLE_STACK_TYPE,
    JS_ASYNC_FROM_SYNC_ITERATOR_TYPE, JS_ASYNC_FUNCTION_OBJECT_TYPE, JS_ASYNC_GENERATOR_OBJECT_TYPE,
    JS_BOUND_FUNCTION_TYPE, JS_CLASS_CONSTRUCTOR_TYPE, JS_COLLATOR_TYPE, JS_CONTEXT_EXTENSION_OBJECT_TYPE,
    JS_DATA_VIEW_TYPE, JS_DATE_TIME_FORMAT_TYPE, JS_DATE_TYPE, JS_DEFERRED_MODULE_NAMESPACE_TYPE,
    JS_DETACHED_TYPED_ARRAY_TYPE, JS_DISPLAY_NAMES_TYPE, JS_DISPOSABLE_STACK_BASE_TYPE, JS_DURATION_FORMAT_TYPE,
    JS_ERROR_TYPE, JS_EXTERNAL_OBJECT_TYPE, JS_FINALIZATION_REGISTRY_TYPE, JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE,
    JS_FUNCTION_WITH_PROTOTYPE_TYPE, JS_GENERATOR_OBJECT_TYPE, JS_GLOBAL_OBJECT_TYPE, JS_GLOBAL_PROXY_TYPE,
    JS_ITERATOR_CONCAT_HELPER_TYPE, JS_ITERATOR_DROP_HELPER_TYPE, JS_ITERATOR_FILTER_HELPER_TYPE,
    JS_ITERATOR_FLAT_MAP_HELPER_TYPE, JS_ITERATOR_MAP_HELPER_TYPE, JS_ITERATOR_PROTOTYPE_TYPE,
    JS_ITERATOR_TAKE_HELPER_TYPE, JS_ITERATOR_ZIP_HELPER_TYPE, JS_ITERATOR_ZIP_KEYED_HELPER_TYPE,
    JS_LAST_DUMMY_API_OBJECT_TYPE, JS_LIST_FORMAT_TYPE, JS_LOCALE_TYPE, JS_MAP_ITERATOR_PROTOTYPE_TYPE,
    JS_MAP_KEY_ITERATOR_TYPE, JS_MAP_KEY_VALUE_ITERATOR_TYPE, JS_MAP_TYPE, JS_MAP_VALUE_ITERATOR_TYPE,
    JS_MESSAGE_OBJECT_TYPE, JS_MODULE_NAMESPACE_TYPE, JS_NUMBER_FORMAT_TYPE, JS_OBJECT_PROTOTYPE_TYPE, JS_OBJECT_TYPE,
    JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE, JS_PLURAL_RULES_TYPE, JS_PRIMITIVE_WRAPPER_TYPE, JS_PROMISE_CONSTRUCTOR_TYPE,
    JS_PROMISE_PROTOTYPE_TYPE, JS_PROMISE_TYPE, JS_PROXY_TYPE, JS_RAB_GSAB_DATA_VIEW_TYPE, JS_RAW_JSON_TYPE,
    JS_REG_EXP_CONSTRUCTOR_TYPE, JS_REG_EXP_PROTOTYPE_TYPE, JS_REG_EXP_STRING_ITERATOR_TYPE, JS_REG_EXP_TYPE,
    JS_RELATIVE_TIME_FORMAT_TYPE, JS_SEGMENTER_TYPE, JS_SEGMENTS_TYPE, JS_SEGMENT_ITERATOR_TYPE,
    JS_SET_ITERATOR_PROTOTYPE_TYPE, JS_SET_KEY_VALUE_ITERATOR_TYPE, JS_SET_PROTOTYPE_TYPE, JS_SET_TYPE,
    JS_SET_VALUE_ITERATOR_TYPE, JS_SHADOW_REALM_TYPE, JS_SPECIAL_API_OBJECT_TYPE, JS_STRING_ITERATOR_PROTOTYPE_TYPE,
    JS_STRING_ITERATOR_TYPE, JS_SYNC_DISPOSABLE_STACK_TYPE, JS_TEMPORAL_DURATION_TYPE, JS_TEMPORAL_INSTANT_TYPE,
    JS_TEMPORAL_PLAIN_DATE_TIME_TYPE, JS_TEMPORAL_PLAIN_DATE_TYPE, JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE,
    JS_TEMPORAL_PLAIN_TIME_TYPE, JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE, JS_TEMPORAL_ZONED_DATE_TIME_TYPE,
    JS_TYPED_ARRAY_PROTOTYPE_TYPE, JS_TYPED_ARRAY_TYPE, JS_V8_BREAK_ITERATOR_TYPE, JS_VALID_ITERATOR_WRAPPER_TYPE,
    JS_WEAK_MAP_TYPE, JS_WEAK_REF_TYPE, JS_WEAK_SET_TYPE, JS_WRAPPED_FUNCTION_TYPE, LOAD_HANDLER_TYPE, MAP_TYPE,
    MEGA_DOM_HANDLER_TYPE, MODULE_CONTEXT_TYPE, MODULE_REQUEST_TYPE, NAME_DICTIONARY_TYPE,
    NAME_TO_INDEX_HASH_TABLE_TYPE, NATIVE_CONTEXT_TYPE, NUMBER_DICTIONARY_TYPE, OBJECT_BOILERPLATE_DESCRIPTION_TYPE,
    OBJECT_TEMPLATE_INFO_TYPE, ODDBALL_TYPE, ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE, ORDERED_HASH_MAP_TYPE,
    ORDERED_HASH_SET_TYPE, ORDERED_NAME_DICTIONARY_TYPE, PREPARSE_DATA_TYPE, PROMISE_CAPABILITY_TYPE,
    PROMISE_FULFILL_REACTION_JOB_TASK_TYPE, PROMISE_REACTION_TYPE, PROMISE_REJECT_REACTION_JOB_TASK_TYPE,
    PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE, PROPERTY_ARRAY_TYPE, PROPERTY_CELL_TYPE, PROPERTY_DESCRIPTOR_OBJECT_TYPE,
    PROTECTED_FIXED_ARRAY_TYPE, PROTECTED_WEAK_FIXED_ARRAY_TYPE, PROTOTYPE_INFO_TYPE,
    PROTOTYPE_SHARED_CLOSURE_INFO_TYPE, REGISTERED_SYMBOL_TABLE_TYPE, REG_EXP_BOILERPLATE_DESCRIPTION_TYPE,
    REG_EXP_DATA_TYPE, REG_EXP_DATA_WRAPPER_TYPE, REG_EXP_MATCH_INFO_TYPE, SCOPE_INFO_TYPE, SCRIPT_CONTEXT_TABLE_TYPE,
    SCRIPT_CONTEXT_TYPE, SCRIPT_OR_MODULE_TYPE, SCRIPT_TYPE, SEQ_ONE_BYTE_STRING_TYPE, SEQ_TWO_BYTE_STRING_TYPE,
    SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE, SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE, SHARED_FUNCTION_INFO_TYPE,
    SHARED_FUNCTION_INFO_WRAPPER_TYPE, SHARED_SEQ_ONE_BYTE_STRING_TYPE, SHARED_SEQ_TWO_BYTE_STRING_TYPE,
    SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE, SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE,
    SIMPLE_NAME_DICTIONARY_TYPE, SIMPLE_NUMBER_DICTIONARY_TYPE, SLICED_ONE_BYTE_STRING_TYPE,
    SLICED_TWO_BYTE_STRING_TYPE, SLOPPY_ARGUMENTS_ELEMENTS_TYPE, SMALL_ORDERED_HASH_MAP_TYPE,
    SMALL_ORDERED_HASH_SET_TYPE, SMALL_ORDERED_NAME_DICTIONARY_TYPE, SORT_STATE_TYPE,
    SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE, SOURCE_TEXT_MODULE_TYPE, STACK_FRAME_INFO_TYPE, STACK_TRACE_INFO_TYPE,
    STORE_HANDLER_TYPE, SWISS_NAME_DICTIONARY_TYPE, SYMBOL_TYPE, SYNTHETIC_MODULE_TYPE,
    TEMPLATE_OBJECT_DESCRIPTION_TYPE, THIN_ONE_BYTE_STRING_TYPE, THIN_TWO_BYTE_STRING_TYPE, TRANSITION_ARRAY_TYPE,
    TRUSTED_BYTE_ARRAY_TYPE, TRUSTED_FIXED_ARRAY_TYPE, TRUSTED_FOREIGN_TYPE, TRUSTED_WEAK_FIXED_ARRAY_TYPE,
    TUPLE2_TYPE, TURBOFAN_BITSET_TYPE_TYPE, TURBOFAN_HEAP_CONSTANT_TYPE_TYPE, TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE,
    TURBOFAN_RANGE_TYPE_TYPE, TURBOFAN_UNION_TYPE_TYPE, TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE,
    TURBOSHAFT_FLOAT64_SET_TYPE_TYPE, TURBOSHAFT_WORD32_RANGE_TYPE_TYPE, TURBOSHAFT_WORD32_SET_TYPE_TYPE,
    TURBOSHAFT_WORD64_RANGE_TYPE_TYPE, TURBOSHAFT_WORD64_SET_TYPE_TYPE, UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE,
    UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE, UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE,
    UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE, UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE,
    UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE, UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE,
    UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE, UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE,
    UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE, UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE,
    UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE, UNINITIALIZED_HEAP_NUMBER_TYPE, WASM_ARRAY_TYPE,
    WASM_CAPI_FUNCTION_DATA_TYPE, WASM_CONTINUATION_OBJECT_TYPE, WASM_CUSTOM_MAP_TYPE, WASM_CUSTOM_MAP_WRAPPER_TYPE,
    WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE, WASM_DISPATCH_TABLE_TYPE, WASM_EXCEPTION_PACKAGE_TYPE,
    WASM_EXCEPTION_TAG_TYPE, WASM_EXPORTED_FUNCTION_DATA_TYPE, WASM_FAST_API_CALL_DATA_TYPE, WASM_FUNCTION_DATA_TYPE,
    WASM_FUNC_REF_TYPE, WASM_GLOBAL_OBJECT_TYPE, WASM_IMPORT_DATA_TYPE, WASM_INSTANCE_OBJECT_TYPE,
    WASM_INTERNAL_FUNCTION_TYPE, WASM_MEMORY_OBJECT_TYPE, WASM_MODULE_OBJECT_TYPE, WASM_NULL_TYPE,
    WASM_RESUME_DATA_TYPE, WASM_STACK_OBJECT_TYPE, WASM_STRING_VIEW_ITER_TYPE, WASM_STRUCT_TYPE,
    WASM_SUSPENDER_OBJECT_TYPE, WASM_SUSPENDING_OBJECT_TYPE, WASM_TABLE_OBJECT_TYPE, WASM_TAG_OBJECT_TYPE,
    WASM_TRUSTED_INSTANCE_DATA_TYPE, WASM_TYPE_INFO_TYPE, WASM_VALUE_OBJECT_TYPE, WEAK_ARRAY_LIST_TYPE, WEAK_CELL_TYPE,
    WEAK_FIXED_ARRAY_TYPE, WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE, WITH_CONTEXT_TYPE,
};
use crate::src::objects::map::Map;
use crate::src::objects::oddball_predicates::IsInaccessible;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable, root_index};
use crate::src::utils::utils::PrintF__IO_FILE_ptr;

pub static kHeader: rt::Global<*const i8> = rt::Global::new(c"#!/usr/bin/env python3\n# Copyright 2019 the V8 project authors. All rights reserved.\n# Use of this source code is governed by a BSD-style license that can\n# be found in the LICENSE file.\n\n# This file is automatically generated by mkgrokdump and should not\n# be modified manually.\n\n# List of known V8 instance types.\n# yapf: disable\n\n".as_ptr());

pub static kBuild: rt::Global<*const i8> = rt::Global::new(c"shipping".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockArrayBufferAllocator {
    pub base: ArrayBuffer_Allocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockArrayBufferAllocator_vtable {
    pub destroy: unsafe fn(*mut MockArrayBufferAllocator),
    pub delete: unsafe fn(*mut MockArrayBufferAllocator),
    pub Allocate: unsafe fn(*mut MockArrayBufferAllocator, usize) -> *mut rt::c_void,
    pub AllocateUninitialized: unsafe fn(*mut MockArrayBufferAllocator, usize) -> *mut rt::c_void,
    pub Free: unsafe fn(*mut MockArrayBufferAllocator, *mut rt::c_void, usize),
    pub MaxAllocationSize: unsafe fn(*const MockArrayBufferAllocator) -> usize,
    pub GetPageAllocator: unsafe fn(*mut MockArrayBufferAllocator) -> *mut PageAllocator,
}

pub static MockArrayBufferAllocator_VTABLE: rt::Const<(rt::VTable<MockArrayBufferAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockArrayBufferAllocator_vtable {
            destroy: MockArrayBufferAllocator::dtor,
            delete: |p0| unsafe {
                MockArrayBufferAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Allocate: MockArrayBufferAllocator::Allocate,
            AllocateUninitialized: MockArrayBufferAllocator::AllocateUninitialized,
            Free: MockArrayBufferAllocator::Free,
            MaxAllocationSize: |p0| unsafe {
                ArrayBuffer_Allocator::MaxAllocationSize(p0 as *const ArrayBuffer_Allocator)
            },
            GetPageAllocator: |p0| unsafe { ArrayBuffer_Allocator::GetPageAllocator(p0 as *mut ArrayBuffer_Allocator) },
        },
    },));

impl MockArrayBufferAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ArrayBuffer_Allocator::new() };
        this.base.vptr = &raw const MockArrayBufferAllocator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuffer_Allocator::dtor(this as *mut ArrayBuffer_Allocator); }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, length: usize) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }

    #[inline]
    pub unsafe fn AllocateUninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn Free(this: *mut Self, p: *mut rt::c_void, p2: usize) {}
}

pub unsafe fn DumpKnownMap(out: *mut _IO_FILE, heap: *mut Heap, space_name: *const i8, object: Tagged_HeapObject) {
    let roots = ReadOnlyRoots::new(heap);
    let mut root_name: *const i8 = std::ptr::null::<i8>();
    let map = Cast_Map_HeapObject_Tagged(object, SourceLocation::CurrentIfDebug());
    let root_ptr: isize = map.base.base.ptr() as isize & (NormalPage::kPageSize - 1) as isize;
    if root_name.is_null() && object.base.op_eq_1_usize(roots.undefined_value().base.base.base) {
        root_name = c"UndefinedValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.the_hole_value().base.base.base) {
        root_name = c"TheHoleValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.null_value().base.base.base) {
        root_name = c"NullValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.true_value().base.base.base) {
        root_name = c"TrueValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.false_value().base.base.base) {
        root_name = c"FalseValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_string().base.base.base) {
        root_name = c"empty_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.prototype_string().base.base.base) {
        root_name = c"prototype_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.name_string().base.base.base) {
        root_name = c"name_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.length_string().base.base.base) {
        root_name = c"length_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.byte_array_map().base.base.base) {
        root_name = c"ByteArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.fixed_array_map().base.base.base) {
        root_name = c"FixedArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.fixed_cow_array_map().base.base.base) {
        root_name = c"FixedCOWArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.fixed_double_array_map().base.base.base) {
        root_name = c"FixedDoubleArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.hash_table_map().base.base.base) {
        root_name = c"HashTableMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.symbol_map().base.base.base) {
        root_name = c"SymbolMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.seq_one_byte_string_map().base.base.base) {
        root_name = c"SeqOneByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.internalized_one_byte_string_map().base.base.base) {
        root_name = c"InternalizedOneByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.shared_function_info_map().base.base.base) {
        root_name = c"SharedFunctionInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.cell_map().base.base.base) {
        root_name = c"CellMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.global_property_cell_map().base.base.base) {
        root_name = c"GlobalPropertyCellMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.heap_number_map().base.base.base) {
        root_name = c"HeapNumberMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.transition_array_map().base.base.base) {
        root_name = c"TransitionArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.property_array_map().base.base.base) {
        root_name = c"PropertyArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.weak_fixed_array_map().base.base.base) {
        root_name = c"WeakFixedArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_enum_cache().base.base.base) {
        root_name = c"EmptyEnumCache".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_scope_info().base.base.base) {
        root_name = c"EmptyScopeInfo".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_property_array().base.base.base) {
        root_name = c"EmptyPropertyArray".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_fixed_array().base.base.base) {
        root_name = c"EmptyFixedArray".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_descriptor_array().base.base.base) {
        root_name = c"EmptyDescriptorArray".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_weak_array_list().base.base.base) {
        root_name = c"EmptyWeakArrayList".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.invalid_prototype_validity_cell().base.base.base) {
        root_name = c"InvalidPrototypeValidityCell".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.many_closures_cell().base.base.base) {
        root_name = c"ManyClosuresCell".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.arguments_marker().base.base.base) {
        root_name = c"ArgumentsMarker".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.exception().base.base.base) {
        root_name = c"Exception".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.hash_table_hole_value().base.base.base) {
        root_name = c"HashTableHoleValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.optimized_out().base.base.base) {
        root_name = c"OptimizedOut".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.promise_hole_value().base.base.base) {
        root_name = c"PromiseHoleValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.property_cell_hole_value().base.base.base) {
        root_name = c"PropertyCellHoleValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.stale_register().base.base.base) {
        root_name = c"StaleRegister".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.termination_exception().base.base.base) {
        root_name = c"TerminationException".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.tdz_hole_value().base.base.base) {
        root_name = c"TdzHoleValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.uninitialized_value().base.base.base) {
        root_name = c"UninitializedValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.meta_map().base.base.base) {
        root_name = c"MetaMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.weak_homomorphic_fixed_array_map().base.base.base) {
        root_name = c"WeakHomomorphicFixedArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.free_space_map().base.base.base) {
        root_name = c"FreeSpaceMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.one_pointer_filler_map().base.base.base) {
        root_name = c"OnePointerFillerMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.two_pointer_filler_map().base.base.base) {
        root_name = c"TwoPointerFillerMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.accessor_info_map().base.base.base) {
        root_name = c"AccessorInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.array_list_map().base.base.base) {
        root_name = c"ArrayListMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.bigint_map().base.base.base) {
        root_name = c"BigIntMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.closure_feedback_cell_array_map().base.base.base) {
        root_name = c"ClosureFeedbackCellArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.context_cell_map().base.base.base) {
        root_name = c"ContextCellMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.coverage_info_map().base.base.base) {
        root_name = c"CoverageInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dictionary_template_info_map().base.base.base) {
        root_name = c"DictionaryTemplateInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.double_string_cache_map().base.base.base) {
        root_name = c"DoubleStringCacheMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.feedback_metadata_map().base.base.base) {
        root_name = c"FeedbackMetadataArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.feedback_vector_map().base.base.base) {
        root_name = c"FeedbackVectorMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.foreign_map().base.base.base) {
        root_name = c"ForeignMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.hash_seed_wrapper_map().base.base.base) {
        root_name = c"HashSeedWrapperMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.function_template_info_map().base.base.base) {
        root_name = c"FunctionTemplateInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.global_dictionary_map().base.base.base) {
        root_name = c"GlobalDictionaryMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.interceptor_info_map().base.base.base) {
        root_name = c"InterceptorInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.many_closures_cell_map().base.base.base) {
        root_name = c"ManyClosuresCellMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.mega_dom_handler_map().base.base.base) {
        root_name = c"MegaDomHandlerMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.module_info_map().base.base.base) {
        root_name = c"ModuleInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.name_dictionary_map().base.base.base) {
        root_name = c"NameDictionaryMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.name_to_index_hash_table_map().base.base.base) {
        root_name = c"NameToIndexHashTableMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.no_closures_cell_map().base.base.base) {
        root_name = c"NoClosuresCellMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.number_dictionary_map().base.base.base) {
        root_name = c"NumberDictionaryMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.object_boilerplate_description_map().base.base.base) {
        root_name = c"ObjectBoilerplateDescriptionMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.object_template_info_map().base.base.base) {
        root_name = c"ObjectTemplateInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.one_closure_cell_map().base.base.base) {
        root_name = c"OneClosureCellMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ordered_hash_map_map().base.base.base) {
        root_name = c"OrderedHashMapMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ordered_hash_set_map().base.base.base) {
        root_name = c"OrderedHashSetMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ordered_name_dictionary_map().base.base.base) {
        root_name = c"OrderedNameDictionaryMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.preparse_data_map().base.base.base) {
        root_name = c"PreparseDataMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.regexp_match_info_map().base.base.base) {
        root_name = c"RegExpMatchInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.registered_symbol_table_map().base.base.base) {
        root_name = c"RegisteredSymbolTableMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.scope_info_map().base.base.base) {
        root_name = c"ScopeInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.script_context_table_map().base.base.base) {
        root_name = c"ScriptContextTableMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.sloppy_arguments_elements_map().base.base.base) {
        root_name = c"SloppyArgumentsElementsMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.simple_name_dictionary_map().base.base.base) {
        root_name = c"SimpleNameDictionaryMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.simple_number_dictionary_map().base.base.base) {
        root_name = c"SimpleNumberDictionaryMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.small_ordered_hash_map_map().base.base.base) {
        root_name = c"SmallOrderedHashMapMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.small_ordered_hash_set_map().base.base.base) {
        root_name = c"SmallOrderedHashSetMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.small_ordered_name_dictionary_map().base.base.base) {
        root_name = c"SmallOrderedNameDictionaryMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.source_text_module_map().base.base.base) {
        root_name = c"SourceTextModuleMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.swiss_name_dictionary_map().base.base.base) {
        root_name = c"SwissNameDictionaryMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.synthetic_module_map().base.base.base) {
        root_name = c"SyntheticModuleMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_func_ref_map().base.base.base) {
        root_name = c"WasmFuncRefMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_null_map().base.base.base) {
        root_name = c"WasmNullMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_resume_data_map().base.base.base) {
        root_name = c"WasmResumeDataMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_continuation_object_map().base.base.base) {
        root_name = c"WasmContinuationObjectMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_stack_object_map().base.base.base) {
        root_name = c"WasmStackObjectMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_type_info_map().base.base.base) {
        root_name = c"WasmTypeInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.weak_array_list_map().base.base.base) {
        root_name = c"WeakArrayListMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ephemeron_hash_table_map().base.base.base) {
        root_name = c"EphemeronHashTableMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.embedder_data_array_map().base.base.base) {
        root_name = c"EmbedderDataArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.weak_cell_map().base.base.base) {
        root_name = c"WeakCellMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.uninitialized_heap_number_map().base.base.base) {
        root_name = c"UninitializedHeapNumberMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.atom_regexp_data_map().base.base.base) {
        root_name = c"AtomRegExpDataMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.code_map().base.base.base) {
        root_name = c"CodeMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.debug_info_map().base.base.base) {
        root_name = c"DebugInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.instruction_stream_map().base.base.base) {
        root_name = c"InstructionStreamMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.interpreter_data_map().base.base.base) {
        root_name = c"InterpreterDataMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ir_regexp_data_map().base.base.base) {
        root_name = c"IrRegExpDataMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.protected_fixed_array_map().base.base.base) {
        root_name = c"ProtectedFixedArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.protected_weak_fixed_array_map().base.base.base) {
        root_name = c"ProtectedWeakFixedArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.regexp_data_map().base.base.base) {
        root_name = c"RegExpDataMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.shared_function_info_wrapper_map().base.base.base) {
        root_name = c"SharedFunctionInfoWrapperMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.trusted_foreign_map().base.base.base) {
        root_name = c"TrustedForeignMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.trusted_weak_fixed_array_map().base.base.base) {
        root_name = c"TrustedWeakFixedArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_capi_function_data_map().base.base.base) {
        root_name = c"WasmCapiFunctionDataMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_dispatch_table_map().base.base.base) {
        root_name = c"WasmDispatchTableMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_dispatch_table_for_imports_map().base.base.base) {
        root_name = c"WasmDispatchTableForImportsMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_exported_function_data_map().base.base.base) {
        root_name = c"WasmExportedFunctionDataMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_import_data_map().base.base.base) {
        root_name = c"WasmImportDataMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_internal_function_map().base.base.base) {
        root_name = c"WasmInternalFunctionMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_suspender_object_map().base.base.base) {
        root_name = c"WasmSuspenderObjectMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_trusted_instance_data_map().base.base.base) {
        root_name = c"WasmTrustedInstanceDataMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.bytecode_array_map().base.base.base) {
        root_name = c"BytecodeArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.trusted_byte_array_map().base.base.base) {
        root_name = c"TrustedByteArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.trusted_fixed_array_map().base.base.base) {
        root_name = c"TrustedFixedArrayMap".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(roots.uncompiled_data_without_preparse_data_map().base.base.base)
    {
        root_name = c"UncompiledDataWithoutPreparseDataMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.uncompiled_data_with_preparse_data_map().base.base.base) {
        root_name = c"UncompiledDataWithPreparseDataMap".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(roots.uncompiled_data_without_preparse_data_with_job_map().base.base.base)
    {
        root_name = c"UncompiledDataWithoutPreparseDataWithJobMap".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(roots.uncompiled_data_with_preparse_data_and_job_map().base.base.base)
    {
        root_name = c"UncompiledDataWithPreparseDataAndJobMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.seq_two_byte_string_map().base.base.base) {
        root_name = c"SeqTwoByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.cons_two_byte_string_map().base.base.base) {
        root_name = c"ConsTwoByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.cons_one_byte_string_map().base.base.base) {
        root_name = c"ConsOneByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.thin_two_byte_string_map().base.base.base) {
        root_name = c"ThinTwoByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.thin_one_byte_string_map().base.base.base) {
        root_name = c"ThinOneByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.sliced_two_byte_string_map().base.base.base) {
        root_name = c"SlicedTwoByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.sliced_one_byte_string_map().base.base.base) {
        root_name = c"SlicedOneByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.external_two_byte_string_map().base.base.base) {
        root_name = c"ExternalTwoByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.external_one_byte_string_map().base.base.base) {
        root_name = c"ExternalOneByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.internalized_two_byte_string_map().base.base.base) {
        root_name = c"InternalizedTwoByteStringMap".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(roots.external_internalized_two_byte_string_map().base.base.base)
    {
        root_name = c"ExternalInternalizedTwoByteStringMap".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(roots.external_internalized_one_byte_string_map().base.base.base)
    {
        root_name = c"ExternalInternalizedOneByteStringMap".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(roots.uncached_external_internalized_two_byte_string_map().base.base.base)
    {
        root_name = c"UncachedExternalInternalizedTwoByteStringMap".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(roots.uncached_external_internalized_one_byte_string_map().base.base.base)
    {
        root_name = c"UncachedExternalInternalizedOneByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.uncached_external_two_byte_string_map().base.base.base) {
        root_name = c"UncachedExternalTwoByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.uncached_external_one_byte_string_map().base.base.base) {
        root_name = c"UncachedExternalOneByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.shared_seq_one_byte_string_map().base.base.base) {
        root_name = c"SharedSeqOneByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.shared_seq_two_byte_string_map().base.base.base) {
        root_name = c"SharedSeqTwoByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.shared_external_one_byte_string_map().base.base.base) {
        root_name = c"SharedExternalOneByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.shared_external_two_byte_string_map().base.base.base) {
        root_name = c"SharedExternalTwoByteStringMap".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(roots.shared_uncached_external_one_byte_string_map().base.base.base)
    {
        root_name = c"SharedUncachedExternalOneByteStringMap".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(roots.shared_uncached_external_two_byte_string_map().base.base.base)
    {
        root_name = c"SharedUncachedExternalTwoByteStringMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.undefined_map().base.base.base) {
        root_name = c"UndefinedMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.null_map().base.base.base) {
        root_name = c"NullMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.boolean_map().base.base.base) {
        root_name = c"BooleanMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.hole_map().base.base.base) {
        root_name = c"HoleMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.descriptor_array_map().base.base.base) {
        root_name = c"DescriptorArrayMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.on_heap_basic_block_profiler_data_map().base.base.base) {
        root_name = c"OnHeapBasicBlockProfilerDataMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.turbofan_bitset_type_map().base.base.base) {
        root_name = c"TurbofanBitsetTypeMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.turbofan_union_type_map().base.base.base) {
        root_name = c"TurbofanUnionTypeMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.turbofan_range_type_map().base.base.base) {
        root_name = c"TurbofanRangeTypeMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.turbofan_heap_constant_type_map().base.base.base) {
        root_name = c"TurbofanHeapConstantTypeMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.turbofan_other_number_constant_type_map().base.base.base)
    {
        root_name = c"TurbofanOtherNumberConstantTypeMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.turboshaft_word32range_type_map().base.base.base) {
        root_name = c"TurboshaftWord32RangeTypeMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.turboshaft_word32set_type_map().base.base.base) {
        root_name = c"TurboshaftWord32SetTypeMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.turboshaft_word64range_type_map().base.base.base) {
        root_name = c"TurboshaftWord64RangeTypeMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.turboshaft_word64set_type_map().base.base.base) {
        root_name = c"TurboshaftWord64SetTypeMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.turboshaft_float64range_type_map().base.base.base) {
        root_name = c"TurboshaftFloat64RangeTypeMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.turboshaft_float64set_type_map().base.base.base) {
        root_name = c"TurboshaftFloat64SetTypeMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.sort_state_map().base.base.base) {
        root_name = c"SortStateMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_fast_api_call_data_map().base.base.base) {
        root_name = c"WasmFastApiCallDataMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_string_view_iter_map().base.base.base) {
        root_name = c"WasmStringViewIterMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_byte_array().base.base.base) {
        root_name = c"EmptyByteArray".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_object_boilerplate_description().base.base.base) {
        root_name = c"EmptyObjectBoilerplateDescription".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_array_boilerplate_description().base.base.base) {
        root_name = c"EmptyArrayBoilerplateDescription".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_closure_feedback_cell_array().base.base.base) {
        root_name = c"EmptyClosureFeedbackCellArray".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_slow_element_dictionary().base.base.base) {
        root_name = c"EmptySlowElementDictionary".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_ordered_hash_map().base.base.base) {
        root_name = c"EmptyOrderedHashMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_ordered_hash_set().base.base.base) {
        root_name = c"EmptyOrderedHashSet".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_feedback_metadata().base.base.base) {
        root_name = c"EmptyFeedbackMetadata".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_property_dictionary().base.base.base) {
        root_name = c"EmptyPropertyDictionary".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_ordered_property_dictionary().base.base.base) {
        root_name = c"EmptyOrderedPropertyDictionary".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_swiss_property_dictionary().base.base.base) {
        root_name = c"EmptySwissPropertyDictionary".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.noop_named_interceptor_info().base.base.base) {
        root_name = c"NoOpNamedInterceptorInfo".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.noop_indexed_interceptor_info().base.base.base) {
        root_name = c"NoOpIndexedInterceptorInfo".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_array_list().base.base.base) {
        root_name = c"EmptyArrayList".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_weak_fixed_array().base.base.base) {
        root_name = c"EmptyWeakFixedArray".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.nan_value().base.base.base) {
        root_name = c"NanValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.undefined_nan_value().base.base.base) {
        root_name = c"UndefinedNanValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.hole_nan_value().base.base.base) {
        root_name = c"HoleNanValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.infinity_value().base.base.base) {
        root_name = c"InfinityValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.minus_zero_value().base.base.base) {
        root_name = c"MinusZeroValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.minus_infinity_value().base.base.base) {
        root_name = c"MinusInfinityValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.max_safe_integer().base.base.base) {
        root_name = c"MaxSafeInteger".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.max_uint_32().base.base.base) {
        root_name = c"MaxUInt32".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.smi_min_value().base.base.base) {
        root_name = c"SmiMinValue".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.smi_max_value_plus_one().base.base.base) {
        root_name = c"SmiMaxValuePlusOne".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.self_reference_marker().base.base.base) {
        root_name = c"SelfReferenceMarker".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.basic_block_counters_marker().base.base.base) {
        root_name = c"BasicBlockCountersMarker".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.global_this_binding_scope_info().base.base.base) {
        root_name = c"GlobalThisBindingScopeInfo".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_function_scope_info().base.base.base) {
        root_name = c"EmptyFunctionScopeInfo".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.native_scope_info().base.base.base) {
        root_name = c"NativeScopeInfo".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.shadow_realm_scope_info().base.base.base) {
        root_name = c"ShadowRealmScopeInfo".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.empty_symbol_table().base.base.base) {
        root_name = c"EmptySymbolTable".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.undefined_context_cell().base.base.base) {
        root_name = c"UndefinedContextCell".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.hash_seed().base.base.base) {
        root_name = c"HashSeed".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.preallocated_number_string_table().base.base.base) {
        root_name = c"PreallocatedNumberStringTable".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_null().base.base.base) {
        root_name = c"WasmNull".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.enumerable_string().base.base.base) {
        root_name = c"enumerable_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.configurable_string().base.base.base) {
        root_name = c"configurable_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.value_string().base.base.base) {
        root_name = c"value_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.writable_string().base.base.base) {
        root_name = c"writable_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.adoptText_string().base.base.base) {
        root_name = c"adoptText_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.approximatelySign_string().base.base.base) {
        root_name = c"approximatelySign_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.baseName_string().base.base.base) {
        root_name = c"baseName_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.accounting_string().base.base.base) {
        root_name = c"accounting_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.breakType_string().base.base.base) {
        root_name = c"breakType_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.calendars_string().base.base.base) {
        root_name = c"calendars_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.cardinal_string().base.base.base) {
        root_name = c"cardinal_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.caseFirst_string().base.base.base) {
        root_name = c"caseFirst_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ceil_string().base.base.base) {
        root_name = c"ceil_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.compare_string().base.base.base) {
        root_name = c"compare_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.collation_string().base.base.base) {
        root_name = c"collation_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.collations_string().base.base.base) {
        root_name = c"collations_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.compact_string().base.base.base) {
        root_name = c"compact_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.compactDisplay_string().base.base.base) {
        root_name = c"compactDisplay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.currency_string().base.base.base) {
        root_name = c"currency_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.currencyDisplay_string().base.base.base) {
        root_name = c"currencyDisplay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.currencySign_string().base.base.base) {
        root_name = c"currencySign_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dateStyle_string().base.base.base) {
        root_name = c"dateStyle_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dateTimeField_string().base.base.base) {
        root_name = c"dateTimeField_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dayPeriod_string().base.base.base) {
        root_name = c"dayPeriod_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.daysDisplay_string().base.base.base) {
        root_name = c"daysDisplay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.decimal_string().base.base.base) {
        root_name = c"decimal_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dialect_string().base.base.base) {
        root_name = c"dialect_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.digital_string().base.base.base) {
        root_name = c"digital_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.endRange_string().base.base.base) {
        root_name = c"endRange_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.engineering_string().base.base.base) {
        root_name = c"engineering_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.exceptZero_string().base.base.base) {
        root_name = c"exceptZero_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.expand_string().base.base.base) {
        root_name = c"expand_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.exponentInteger_string().base.base.base) {
        root_name = c"exponentInteger_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.exponentMinusSign_string().base.base.base) {
        root_name = c"exponentMinusSign_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.exponentSeparator_string().base.base.base) {
        root_name = c"exponentSeparator_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.fallback_string().base.base.base) {
        root_name = c"fallback_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.first_string().base.base.base) {
        root_name = c"first_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.firstDay_string().base.base.base) {
        root_name = c"firstDay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.firstDayOfWeek_string().base.base.base) {
        root_name = c"firstDayOfWeek_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.floor_string().base.base.base) {
        root_name = c"floor_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.format_string().base.base.base) {
        root_name = c"format_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.formatMatcher_string().base.base.base) {
        root_name = c"formatMatcher_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.fraction_string().base.base.base) {
        root_name = c"fraction_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.fractionalDigits_string().base.base.base) {
        root_name = c"fractionalDigits_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.fractionalSecond_string().base.base.base) {
        root_name = c"fractionalSecond_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.full_string().base.base.base) {
        root_name = c"full_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.granularity_string().base.base.base) {
        root_name = c"granularity_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.grapheme_string().base.base.base) {
        root_name = c"grapheme_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.group_string().base.base.base) {
        root_name = c"group_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.h11_string().base.base.base) {
        root_name = c"h11_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.h12_string().base.base.base) {
        root_name = c"h12_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.h23_string().base.base.base) {
        root_name = c"h23_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.h24_string().base.base.base) {
        root_name = c"h24_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.halfCeil_string().base.base.base) {
        root_name = c"halfCeil_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.halfEven_string().base.base.base) {
        root_name = c"halfEven_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.halfExpand_string().base.base.base) {
        root_name = c"halfExpand_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.halfFloor_string().base.base.base) {
        root_name = c"halfFloor_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.halfTrunc_string().base.base.base) {
        root_name = c"halfTrunc_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.hour12_string().base.base.base) {
        root_name = c"hour12_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.hourCycle_string().base.base.base) {
        root_name = c"hourCycle_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.hourCycles_string().base.base.base) {
        root_name = c"hourCycles_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.hoursDisplay_string().base.base.base) {
        root_name = c"hoursDisplay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ideo_string().base.base.base) {
        root_name = c"ideo_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ignorePunctuation_string().base.base.base) {
        root_name = c"ignorePunctuation_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Invalid_Date_string().base.base.base) {
        root_name = c"Invalid_Date_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.integer_string().base.base.base) {
        root_name = c"integer_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.isWordLike_string().base.base.base) {
        root_name = c"isWordLike_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.kana_string().base.base.base) {
        root_name = c"kana_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.language_string().base.base.base) {
        root_name = c"language_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.languageDisplay_string().base.base.base) {
        root_name = c"languageDisplay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.lessPrecision_string().base.base.base) {
        root_name = c"lessPrecision_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.letter_string().base.base.base) {
        root_name = c"letter_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.list_string().base.base.base) {
        root_name = c"list_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.literal_string().base.base.base) {
        root_name = c"literal_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.locale_string().base.base.base) {
        root_name = c"locale_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.localeMatcher_string().base.base.base) {
        root_name = c"localeMatcher_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.loose_string().base.base.base) {
        root_name = c"loose_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.lower_string().base.base.base) {
        root_name = c"lower_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ltr_string().base.base.base) {
        root_name = c"ltr_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.maximumFractionDigits_string().base.base.base) {
        root_name = c"maximumFractionDigits_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.maximumSignificantDigits_string().base.base.base) {
        root_name = c"maximumSignificantDigits_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.microsecondsDisplay_string().base.base.base) {
        root_name = c"microsecondsDisplay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.millisecondsDisplay_string().base.base.base) {
        root_name = c"millisecondsDisplay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.min2_string().base.base.base) {
        root_name = c"min2_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.minimalDays_string().base.base.base) {
        root_name = c"minimalDays_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.minimumFractionDigits_string().base.base.base) {
        root_name = c"minimumFractionDigits_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.minimumIntegerDigits_string().base.base.base) {
        root_name = c"minimumIntegerDigits_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.minimumSignificantDigits_string().base.base.base) {
        root_name = c"minimumSignificantDigits_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.minus_0().base.base.base) {
        root_name = c"minus_0".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.minusSign_string().base.base.base) {
        root_name = c"minusSign_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.minutesDisplay_string().base.base.base) {
        root_name = c"minutesDisplay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.monthsDisplay_string().base.base.base) {
        root_name = c"monthsDisplay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.morePrecision_string().base.base.base) {
        root_name = c"morePrecision_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.nan_string().base.base.base) {
        root_name = c"nan_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.nanosecondsDisplay_string().base.base.base) {
        root_name = c"nanosecondsDisplay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.narrowSymbol_string().base.base.base) {
        root_name = c"narrowSymbol_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.negative_string().base.base.base) {
        root_name = c"negative_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.never_string().base.base.base) {
        root_name = c"never_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.none_string().base.base.base) {
        root_name = c"none_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.notation_string().base.base.base) {
        root_name = c"notation_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.normal_string().base.base.base) {
        root_name = c"normal_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.numberingSystem_string().base.base.base) {
        root_name = c"numberingSystem_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.numberingSystems_string().base.base.base) {
        root_name = c"numberingSystems_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.numeric_string().base.base.base) {
        root_name = c"numeric_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ordinal_string().base.base.base) {
        root_name = c"ordinal_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.percentSign_string().base.base.base) {
        root_name = c"percentSign_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.plusSign_string().base.base.base) {
        root_name = c"plusSign_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.quarter_string().base.base.base) {
        root_name = c"quarter_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.region_string().base.base.base) {
        root_name = c"region_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.relatedYear_string().base.base.base) {
        root_name = c"relatedYear_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.roundingPriority_string().base.base.base) {
        root_name = c"roundingPriority_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.rtl_string().base.base.base) {
        root_name = c"rtl_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.scientific_string().base.base.base) {
        root_name = c"scientific_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.secondsDisplay_string().base.base.base) {
        root_name = c"secondsDisplay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.segment_string().base.base.base) {
        root_name = c"segment_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.SegmentIterator_string().base.base.base) {
        root_name = c"SegmentIterator_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Segments_string().base.base.base) {
        root_name = c"Segments_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.sensitivity_string().base.base.base) {
        root_name = c"sensitivity_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.sep_string().base.base.base) {
        root_name = c"sep_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.shared_string().base.base.base) {
        root_name = c"shared_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.signDisplay_string().base.base.base) {
        root_name = c"signDisplay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.standard_string().base.base.base) {
        root_name = c"standard_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.startRange_string().base.base.base) {
        root_name = c"startRange_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.strict_string().base.base.base) {
        root_name = c"strict_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.stripIfInteger_string().base.base.base) {
        root_name = c"stripIfInteger_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.style_string().base.base.base) {
        root_name = c"style_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.term_string().base.base.base) {
        root_name = c"term_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.textInfo_string().base.base.base) {
        root_name = c"textInfo_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.timeStyle_string().base.base.base) {
        root_name = c"timeStyle_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.timeZones_string().base.base.base) {
        root_name = c"timeZones_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.trailingZeroDisplay_string().base.base.base) {
        root_name = c"trailingZeroDisplay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.trunc_string().base.base.base) {
        root_name = c"trunc_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.two_digit_string().base.base.base) {
        root_name = c"two_digit_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.type_string().base.base.base) {
        root_name = c"type_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.unknown_string().base.base.base) {
        root_name = c"unknown_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.upper_string().base.base.base) {
        root_name = c"upper_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.usage_string().base.base.base) {
        root_name = c"usage_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.useGrouping_string().base.base.base) {
        root_name = c"useGrouping_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.unitDisplay_string().base.base.base) {
        root_name = c"unitDisplay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.variants_string().base.base.base) {
        root_name = c"variants_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.weekday_string().base.base.base) {
        root_name = c"weekday_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.weekend_string().base.base.base) {
        root_name = c"weekend_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.weeksDisplay_string().base.base.base) {
        root_name = c"weeksDisplay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.weekInfo_string().base.base.base) {
        root_name = c"weekInfo_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.yearName_string().base.base.base) {
        root_name = c"yearName_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.yearsDisplay_string().base.base.base) {
        root_name = c"yearsDisplay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_nul_string().base.base.base) {
        root_name = c"ascii_nul_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_soh_string().base.base.base) {
        root_name = c"ascii_soh_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_stx_string().base.base.base) {
        root_name = c"ascii_stx_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_etx_string().base.base.base) {
        root_name = c"ascii_etx_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_eot_string().base.base.base) {
        root_name = c"ascii_eot_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_enq_string().base.base.base) {
        root_name = c"ascii_enq_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_ack_string().base.base.base) {
        root_name = c"ascii_ack_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_bel_string().base.base.base) {
        root_name = c"ascii_bel_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_bs_string().base.base.base) {
        root_name = c"ascii_bs_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_ht_string().base.base.base) {
        root_name = c"ascii_ht_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_lf_string().base.base.base) {
        root_name = c"ascii_lf_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_vt_string().base.base.base) {
        root_name = c"ascii_vt_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_ff_string().base.base.base) {
        root_name = c"ascii_ff_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_cr_string().base.base.base) {
        root_name = c"ascii_cr_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_so_string().base.base.base) {
        root_name = c"ascii_so_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_si_string().base.base.base) {
        root_name = c"ascii_si_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_dle_string().base.base.base) {
        root_name = c"ascii_dle_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_dc1_string().base.base.base) {
        root_name = c"ascii_dc1_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_dc2_string().base.base.base) {
        root_name = c"ascii_dc2_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_dc3_string().base.base.base) {
        root_name = c"ascii_dc3_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_dc4_string().base.base.base) {
        root_name = c"ascii_dc4_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_nak_string().base.base.base) {
        root_name = c"ascii_nak_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_syn_string().base.base.base) {
        root_name = c"ascii_syn_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_etb_string().base.base.base) {
        root_name = c"ascii_etb_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_can_string().base.base.base) {
        root_name = c"ascii_can_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_em_string().base.base.base) {
        root_name = c"ascii_em_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_sub_string().base.base.base) {
        root_name = c"ascii_sub_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_esc_string().base.base.base) {
        root_name = c"ascii_esc_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_fs_string().base.base.base) {
        root_name = c"ascii_fs_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_gs_string().base.base.base) {
        root_name = c"ascii_gs_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_rs_string().base.base.base) {
        root_name = c"ascii_rs_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_us_string().base.base.base) {
        root_name = c"ascii_us_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.space_string().base.base.base) {
        root_name = c"space_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.exclamation_mark_string().base.base.base) {
        root_name = c"exclamation_mark_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.double_quotes_string().base.base.base) {
        root_name = c"double_quotes_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.hash_string().base.base.base) {
        root_name = c"hash_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dollar_string().base.base.base) {
        root_name = c"dollar_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.percent_sign_string().base.base.base) {
        root_name = c"percent_sign_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ampersand_string().base.base.base) {
        root_name = c"ampersand_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.single_quote_string().base.base.base) {
        root_name = c"single_quote_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.open_parenthesis_string().base.base.base) {
        root_name = c"open_parenthesis_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.close_parenthesis_string().base.base.base) {
        root_name = c"close_parenthesis_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.asterisk_string().base.base.base) {
        root_name = c"asterisk_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.plus_string().base.base.base) {
        root_name = c"plus_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.comma_string().base.base.base) {
        root_name = c"comma_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.minus_string().base.base.base) {
        root_name = c"minus_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dot_string().base.base.base) {
        root_name = c"dot_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.slash_string().base.base.base) {
        root_name = c"slash_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.zero_string().base.base.base) {
        root_name = c"zero_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.one_string().base.base.base) {
        root_name = c"one_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.two_string().base.base.base) {
        root_name = c"two_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.three_string().base.base.base) {
        root_name = c"three_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.four_string().base.base.base) {
        root_name = c"four_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.five_string().base.base.base) {
        root_name = c"five_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.six_string().base.base.base) {
        root_name = c"six_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.seven_string().base.base.base) {
        root_name = c"seven_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.eight_string().base.base.base) {
        root_name = c"eight_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.nine_string().base.base.base) {
        root_name = c"nine_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.colon_string().base.base.base) {
        root_name = c"colon_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.semicolon_string().base.base.base) {
        root_name = c"semicolon_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.less_than_string().base.base.base) {
        root_name = c"less_than_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.equals_string().base.base.base) {
        root_name = c"equals_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.greater_than_string().base.base.base) {
        root_name = c"greater_than_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.question_mark_string().base.base.base) {
        root_name = c"question_mark_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.at_sign_string().base.base.base) {
        root_name = c"at_sign_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.A_string().base.base.base) {
        root_name = c"A_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.B_string().base.base.base) {
        root_name = c"B_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.C_string().base.base.base) {
        root_name = c"C_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.D_string().base.base.base) {
        root_name = c"D_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.E_string().base.base.base) {
        root_name = c"E_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.F_string().base.base.base) {
        root_name = c"F_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.G_string().base.base.base) {
        root_name = c"G_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.H_string().base.base.base) {
        root_name = c"H_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.I_string().base.base.base) {
        root_name = c"I_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.J_string().base.base.base) {
        root_name = c"J_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.K_string().base.base.base) {
        root_name = c"K_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.L_string().base.base.base) {
        root_name = c"L_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.M_string().base.base.base) {
        root_name = c"M_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.N_string().base.base.base) {
        root_name = c"N_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.O_string().base.base.base) {
        root_name = c"O_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.P_string().base.base.base) {
        root_name = c"P_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Q_string().base.base.base) {
        root_name = c"Q_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.R_string().base.base.base) {
        root_name = c"R_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.S_string().base.base.base) {
        root_name = c"S_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.T_string().base.base.base) {
        root_name = c"T_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.U_string().base.base.base) {
        root_name = c"U_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.V_string().base.base.base) {
        root_name = c"V_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.W_string().base.base.base) {
        root_name = c"W_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.X_string().base.base.base) {
        root_name = c"X_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Y_string().base.base.base) {
        root_name = c"Y_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Z_string().base.base.base) {
        root_name = c"Z_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.open_bracket_string().base.base.base) {
        root_name = c"open_bracket_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.backslash_string().base.base.base) {
        root_name = c"backslash_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.close_bracket_string().base.base.base) {
        root_name = c"close_bracket_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.caret_string().base.base.base) {
        root_name = c"caret_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.underscore_string().base.base.base) {
        root_name = c"underscore_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.backtick_string().base.base.base) {
        root_name = c"backtick_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.a_string().base.base.base) {
        root_name = c"a_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.b_string().base.base.base) {
        root_name = c"b_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.c_string().base.base.base) {
        root_name = c"c_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.d_string().base.base.base) {
        root_name = c"d_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.e_string().base.base.base) {
        root_name = c"e_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.f_string().base.base.base) {
        root_name = c"f_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.g_string().base.base.base) {
        root_name = c"g_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.h_string().base.base.base) {
        root_name = c"h_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.i_string().base.base.base) {
        root_name = c"i_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.j_string().base.base.base) {
        root_name = c"j_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.k_string().base.base.base) {
        root_name = c"k_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.l_string().base.base.base) {
        root_name = c"l_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.m_string().base.base.base) {
        root_name = c"m_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.n_string().base.base.base) {
        root_name = c"n_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.o_string().base.base.base) {
        root_name = c"o_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.p_string().base.base.base) {
        root_name = c"p_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.q_string().base.base.base) {
        root_name = c"q_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.r_string().base.base.base) {
        root_name = c"r_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.s_string().base.base.base) {
        root_name = c"s_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.t_string().base.base.base) {
        root_name = c"t_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.u_string().base.base.base) {
        root_name = c"u_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.v_string().base.base.base) {
        root_name = c"v_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.w_string().base.base.base) {
        root_name = c"w_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.x_string().base.base.base) {
        root_name = c"x_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.y_string().base.base.base) {
        root_name = c"y_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.z_string().base.base.base) {
        root_name = c"z_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.open_brace_string().base.base.base) {
        root_name = c"open_brace_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.pipe_string().base.base.base) {
        root_name = c"pipe_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.close_brace_string().base.base.base) {
        root_name = c"close_brace_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.tilde_string().base.base.base) {
        root_name = c"tilde_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ascii_del_string().base.base.base) {
        root_name = c"ascii_del_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_80_string().base.base.base) {
        root_name = c"latin1_80_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_81_string().base.base.base) {
        root_name = c"latin1_81_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_82_string().base.base.base) {
        root_name = c"latin1_82_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_83_string().base.base.base) {
        root_name = c"latin1_83_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_84_string().base.base.base) {
        root_name = c"latin1_84_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_85_string().base.base.base) {
        root_name = c"latin1_85_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_86_string().base.base.base) {
        root_name = c"latin1_86_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_87_string().base.base.base) {
        root_name = c"latin1_87_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_88_string().base.base.base) {
        root_name = c"latin1_88_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_89_string().base.base.base) {
        root_name = c"latin1_89_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_8a_string().base.base.base) {
        root_name = c"latin1_8a_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_8b_string().base.base.base) {
        root_name = c"latin1_8b_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_8c_string().base.base.base) {
        root_name = c"latin1_8c_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_8d_string().base.base.base) {
        root_name = c"latin1_8d_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_8e_string().base.base.base) {
        root_name = c"latin1_8e_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_8f_string().base.base.base) {
        root_name = c"latin1_8f_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_90_string().base.base.base) {
        root_name = c"latin1_90_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_91_string().base.base.base) {
        root_name = c"latin1_91_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_92_string().base.base.base) {
        root_name = c"latin1_92_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_93_string().base.base.base) {
        root_name = c"latin1_93_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_94_string().base.base.base) {
        root_name = c"latin1_94_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_95_string().base.base.base) {
        root_name = c"latin1_95_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_96_string().base.base.base) {
        root_name = c"latin1_96_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_97_string().base.base.base) {
        root_name = c"latin1_97_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_98_string().base.base.base) {
        root_name = c"latin1_98_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_99_string().base.base.base) {
        root_name = c"latin1_99_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_9a_string().base.base.base) {
        root_name = c"latin1_9a_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_9b_string().base.base.base) {
        root_name = c"latin1_9b_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_9c_string().base.base.base) {
        root_name = c"latin1_9c_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_9d_string().base.base.base) {
        root_name = c"latin1_9d_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_9e_string().base.base.base) {
        root_name = c"latin1_9e_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_9f_string().base.base.base) {
        root_name = c"latin1_9f_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_a0_string().base.base.base) {
        root_name = c"latin1_a0_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_a1_string().base.base.base) {
        root_name = c"latin1_a1_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_a2_string().base.base.base) {
        root_name = c"latin1_a2_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_a3_string().base.base.base) {
        root_name = c"latin1_a3_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_a4_string().base.base.base) {
        root_name = c"latin1_a4_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_a5_string().base.base.base) {
        root_name = c"latin1_a5_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_a6_string().base.base.base) {
        root_name = c"latin1_a6_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_a7_string().base.base.base) {
        root_name = c"latin1_a7_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_a8_string().base.base.base) {
        root_name = c"latin1_a8_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_a9_string().base.base.base) {
        root_name = c"latin1_a9_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_aa_string().base.base.base) {
        root_name = c"latin1_aa_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_ab_string().base.base.base) {
        root_name = c"latin1_ab_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_ac_string().base.base.base) {
        root_name = c"latin1_ac_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_ad_string().base.base.base) {
        root_name = c"latin1_ad_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_ae_string().base.base.base) {
        root_name = c"latin1_ae_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_af_string().base.base.base) {
        root_name = c"latin1_af_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_b0_string().base.base.base) {
        root_name = c"latin1_b0_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_b1_string().base.base.base) {
        root_name = c"latin1_b1_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_b2_string().base.base.base) {
        root_name = c"latin1_b2_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_b3_string().base.base.base) {
        root_name = c"latin1_b3_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_b4_string().base.base.base) {
        root_name = c"latin1_b4_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_b5_string().base.base.base) {
        root_name = c"latin1_b5_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_b6_string().base.base.base) {
        root_name = c"latin1_b6_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_b7_string().base.base.base) {
        root_name = c"latin1_b7_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_b8_string().base.base.base) {
        root_name = c"latin1_b8_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_b9_string().base.base.base) {
        root_name = c"latin1_b9_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_ba_string().base.base.base) {
        root_name = c"latin1_ba_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_bb_string().base.base.base) {
        root_name = c"latin1_bb_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_bc_string().base.base.base) {
        root_name = c"latin1_bc_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_bd_string().base.base.base) {
        root_name = c"latin1_bd_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_be_string().base.base.base) {
        root_name = c"latin1_be_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_bf_string().base.base.base) {
        root_name = c"latin1_bf_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_c0_string().base.base.base) {
        root_name = c"latin1_c0_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_c1_string().base.base.base) {
        root_name = c"latin1_c1_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_c2_string().base.base.base) {
        root_name = c"latin1_c2_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_c3_string().base.base.base) {
        root_name = c"latin1_c3_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_c4_string().base.base.base) {
        root_name = c"latin1_c4_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_c5_string().base.base.base) {
        root_name = c"latin1_c5_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_c6_string().base.base.base) {
        root_name = c"latin1_c6_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_c7_string().base.base.base) {
        root_name = c"latin1_c7_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_c8_string().base.base.base) {
        root_name = c"latin1_c8_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_c9_string().base.base.base) {
        root_name = c"latin1_c9_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_ca_string().base.base.base) {
        root_name = c"latin1_ca_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_cb_string().base.base.base) {
        root_name = c"latin1_cb_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_cc_string().base.base.base) {
        root_name = c"latin1_cc_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_cd_string().base.base.base) {
        root_name = c"latin1_cd_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_ce_string().base.base.base) {
        root_name = c"latin1_ce_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_cf_string().base.base.base) {
        root_name = c"latin1_cf_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_d0_string().base.base.base) {
        root_name = c"latin1_d0_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_d1_string().base.base.base) {
        root_name = c"latin1_d1_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_d2_string().base.base.base) {
        root_name = c"latin1_d2_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_d3_string().base.base.base) {
        root_name = c"latin1_d3_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_d4_string().base.base.base) {
        root_name = c"latin1_d4_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_d5_string().base.base.base) {
        root_name = c"latin1_d5_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_d6_string().base.base.base) {
        root_name = c"latin1_d6_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_d7_string().base.base.base) {
        root_name = c"latin1_d7_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_d8_string().base.base.base) {
        root_name = c"latin1_d8_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_d9_string().base.base.base) {
        root_name = c"latin1_d9_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_da_string().base.base.base) {
        root_name = c"latin1_da_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_db_string().base.base.base) {
        root_name = c"latin1_db_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_dc_string().base.base.base) {
        root_name = c"latin1_dc_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_dd_string().base.base.base) {
        root_name = c"latin1_dd_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_de_string().base.base.base) {
        root_name = c"latin1_de_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_df_string().base.base.base) {
        root_name = c"latin1_df_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_e0_string().base.base.base) {
        root_name = c"latin1_e0_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_e1_string().base.base.base) {
        root_name = c"latin1_e1_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_e2_string().base.base.base) {
        root_name = c"latin1_e2_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_e3_string().base.base.base) {
        root_name = c"latin1_e3_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_e4_string().base.base.base) {
        root_name = c"latin1_e4_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_e5_string().base.base.base) {
        root_name = c"latin1_e5_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_e6_string().base.base.base) {
        root_name = c"latin1_e6_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_e7_string().base.base.base) {
        root_name = c"latin1_e7_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_e8_string().base.base.base) {
        root_name = c"latin1_e8_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_e9_string().base.base.base) {
        root_name = c"latin1_e9_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_ea_string().base.base.base) {
        root_name = c"latin1_ea_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_eb_string().base.base.base) {
        root_name = c"latin1_eb_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_ec_string().base.base.base) {
        root_name = c"latin1_ec_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_ed_string().base.base.base) {
        root_name = c"latin1_ed_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_ee_string().base.base.base) {
        root_name = c"latin1_ee_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_ef_string().base.base.base) {
        root_name = c"latin1_ef_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_f0_string().base.base.base) {
        root_name = c"latin1_f0_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_f1_string().base.base.base) {
        root_name = c"latin1_f1_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_f2_string().base.base.base) {
        root_name = c"latin1_f2_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_f3_string().base.base.base) {
        root_name = c"latin1_f3_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_f4_string().base.base.base) {
        root_name = c"latin1_f4_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_f5_string().base.base.base) {
        root_name = c"latin1_f5_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_f6_string().base.base.base) {
        root_name = c"latin1_f6_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_f7_string().base.base.base) {
        root_name = c"latin1_f7_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_f8_string().base.base.base) {
        root_name = c"latin1_f8_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_f9_string().base.base.base) {
        root_name = c"latin1_f9_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_fa_string().base.base.base) {
        root_name = c"latin1_fa_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_fb_string().base.base.base) {
        root_name = c"latin1_fb_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_fc_string().base.base.base) {
        root_name = c"latin1_fc_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_fd_string().base.base.base) {
        root_name = c"latin1_fd_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_fe_string().base.base.base) {
        root_name = c"latin1_fe_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.latin1_ff_string().base.base.base) {
        root_name = c"latin1_ff_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.add_string().base.base.base) {
        root_name = c"add_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.AggregateError_string().base.base.base) {
        root_name = c"AggregateError_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.alphabet_string().base.base.base) {
        root_name = c"alphabet_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.always_string().base.base.base) {
        root_name = c"always_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.anonymous_string().base.base.base) {
        root_name = c"anonymous_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.apply_string().base.base.base) {
        root_name = c"apply_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Arguments_string().base.base.base) {
        root_name = c"Arguments_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.arguments_string().base.base.base) {
        root_name = c"arguments_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.arguments_to_string().base.base.base) {
        root_name = c"arguments_to_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Array_string().base.base.base) {
        root_name = c"Array_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.array_to_string().base.base.base) {
        root_name = c"array_to_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ArrayBuffer_string().base.base.base) {
        root_name = c"ArrayBuffer_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ArrayIterator_string().base.base.base) {
        root_name = c"ArrayIterator_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.as_string().base.base.base) {
        root_name = c"as_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.assert_string().base.base.base) {
        root_name = c"assert_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.async_string().base.base.base) {
        root_name = c"async_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.auto_string().base.base.base) {
        root_name = c"auto_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.BigInt64Array_string().base.base.base) {
        root_name = c"BigInt64Array_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.BigInt_string().base.base.base) {
        root_name = c"BigInt_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.bigint_string().base.base.base) {
        root_name = c"bigint_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.BigUint64Array_string().base.base.base) {
        root_name = c"BigUint64Array_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.bind_string().base.base.base) {
        root_name = c"bind_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.blank_string().base.base.base) {
        root_name = c"blank_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Boolean_string().base.base.base) {
        root_name = c"Boolean_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.boolean_string().base.base.base) {
        root_name = c"boolean_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.boolean_to_string().base.base.base) {
        root_name = c"boolean_to_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.bound__string().base.base.base) {
        root_name = c"bound__string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.buffer_string().base.base.base) {
        root_name = c"buffer_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.byte_length_string().base.base.base) {
        root_name = c"byte_length_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.byte_offset_string().base.base.base) {
        root_name = c"byte_offset_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.calendar_string().base.base.base) {
        root_name = c"calendar_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.calendarId_string().base.base.base) {
        root_name = c"calendarId_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.calendarName_string().base.base.base) {
        root_name = c"calendarName_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.callee_string().base.base.base) {
        root_name = c"callee_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.caller_string().base.base.base) {
        root_name = c"caller_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.cause_string().base.base.base) {
        root_name = c"cause_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.character_string().base.base.base) {
        root_name = c"character_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.code_string().base.base.base) {
        root_name = c"code_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.column_string().base.base.base) {
        root_name = c"column_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.CompileError_string().base.base.base) {
        root_name = c"CompileError_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.computed_string().base.base.base) {
        root_name = c"computed_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.conjunction_string().base.base.base) {
        root_name = c"conjunction_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.console_string().base.base.base) {
        root_name = c"console_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.constrain_string().base.base.base) {
        root_name = c"constrain_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.construct_string().base.base.base) {
        root_name = c"construct_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.current_string().base.base.base) {
        root_name = c"current_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Date_string().base.base.base) {
        root_name = c"Date_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.date_to_string().base.base.base) {
        root_name = c"date_to_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dateAdd_string().base.base.base) {
        root_name = c"dateAdd_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dateFromFields_string().base.base.base) {
        root_name = c"dateFromFields_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dateUntil_string().base.base.base) {
        root_name = c"dateUntil_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.day_string().base.base.base) {
        root_name = c"day_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dayOfWeek_string().base.base.base) {
        root_name = c"dayOfWeek_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dayOfYear_string().base.base.base) {
        root_name = c"dayOfYear_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.days_string().base.base.base) {
        root_name = c"days_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.daysInMonth_string().base.base.base) {
        root_name = c"daysInMonth_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.daysInWeek_string().base.base.base) {
        root_name = c"daysInWeek_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.daysInYear_string().base.base.base) {
        root_name = c"daysInYear_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.default_string().base.base.base) {
        root_name = c"default_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.defer_string().base.base.base) {
        root_name = c"defer_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Deferred_Module_string().base.base.base) {
        root_name = c"Deferred_Module_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.defineProperty_string().base.base.base) {
        root_name = c"defineProperty_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.deleteProperty_string().base.base.base) {
        root_name = c"deleteProperty_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.detached_string().base.base.base) {
        root_name = c"detached_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.direction_string().base.base.base) {
        root_name = c"direction_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.disambiguation_string().base.base.base) {
        root_name = c"disambiguation_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.disjunction_string().base.base.base) {
        root_name = c"disjunction_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.disposed_string().base.base.base) {
        root_name = c"disposed_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.done_string().base.base.base) {
        root_name = c"done_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dot_brand_string().base.base.base) {
        root_name = c"dot_brand_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dot_catch_string().base.base.base) {
        root_name = c"dot_catch_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dot_default_string().base.base.base) {
        root_name = c"dot_default_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dot_for_string().base.base.base) {
        root_name = c"dot_for_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dot_generator_object_string().base.base.base) {
        root_name = c"dot_generator_object_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dot_home_object_string().base.base.base) {
        root_name = c"dot_home_object_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dot_new_target_string().base.base.base) {
        root_name = c"dot_new_target_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dot_repl_result_string().base.base.base) {
        root_name = c"dot_repl_result_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dot_result_string().base.base.base) {
        root_name = c"dot_result_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dot_static_home_object_string().base.base.base) {
        root_name = c"dot_static_home_object_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dot_switch_tag_string().base.base.base) {
        root_name = c"dot_switch_tag_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dot_this_function_string().base.base.base) {
        root_name = c"dot_this_function_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dotAll_string().base.base.base) {
        root_name = c"dotAll_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.element_string().base.base.base) {
        root_name = c"element_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.epochMilliseconds_string().base.base.base) {
        root_name = c"epochMilliseconds_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.epochNanoseconds_string().base.base.base) {
        root_name = c"epochNanoseconds_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.era_string().base.base.base) {
        root_name = c"era_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.eraYear_string().base.base.base) {
        root_name = c"eraYear_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Error_string().base.base.base) {
        root_name = c"Error_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.error_string().base.base.base) {
        root_name = c"error_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.error_to_string().base.base.base) {
        root_name = c"error_to_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.errors_string().base.base.base) {
        root_name = c"errors_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.eval_string().base.base.base) {
        root_name = c"eval_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.EvalError_string().base.base.base) {
        root_name = c"EvalError_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.exception_string().base.base.base) {
        root_name = c"exception_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.exec_string().base.base.base) {
        root_name = c"exec_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.false_string().base.base.base) {
        root_name = c"false_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.fields_string().base.base.base) {
        root_name = c"fields_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.FinalizationRegistry_string().base.base.base) {
        root_name = c"FinalizationRegistry_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.flags_string().base.base.base) {
        root_name = c"flags_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Float16Array_string().base.base.base) {
        root_name = c"Float16Array_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Float32Array_string().base.base.base) {
        root_name = c"Float32Array_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Float64Array_string().base.base.base) {
        root_name = c"Float64Array_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.fractionalSecondDigits_string().base.base.base) {
        root_name = c"fractionalSecondDigits_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.from_string().base.base.base) {
        root_name = c"from_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.function_native_code_string().base.base.base) {
        root_name = c"function_native_code_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Function_prototype_apply_string().base.base.base) {
        root_name = c"Function_prototype_apply_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Function_prototype_call_string().base.base.base) {
        root_name = c"Function_prototype_call_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Function_string().base.base.base) {
        root_name = c"Function_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.function_string().base.base.base) {
        root_name = c"function_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.function_to_string().base.base.base) {
        root_name = c"function_to_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Generator_string().base.base.base) {
        root_name = c"Generator_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.get_space_string().base.base.base) {
        root_name = c"get_space_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.get_string().base.base.base) {
        root_name = c"get_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.getOffsetNanosecondsFor_string().base.base.base) {
        root_name = c"getOffsetNanosecondsFor_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.getOwnPropertyDescriptor_string().base.base.base) {
        root_name = c"getOwnPropertyDescriptor_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.getPossibleInstantsFor_string().base.base.base) {
        root_name = c"getPossibleInstantsFor_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.getPrototypeOf_string().base.base.base) {
        root_name = c"getPrototypeOf_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.getTimeZoneTransition_string().base.base.base) {
        root_name = c"getTimeZoneTransition_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.global_string().base.base.base) {
        root_name = c"global_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.globalThis_string().base.base.base) {
        root_name = c"globalThis_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.groups_string().base.base.base) {
        root_name = c"groups_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.growable_string().base.base.base) {
        root_name = c"growable_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.has_string().base.base.base) {
        root_name = c"has_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.hasIndices_string().base.base.base) {
        root_name = c"hasIndices_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.hour_string().base.base.base) {
        root_name = c"hour_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.hours_string().base.base.base) {
        root_name = c"hours_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.hoursInDay_string().base.base.base) {
        root_name = c"hoursInDay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.id_string().base.base.base) {
        root_name = c"id_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ignoreCase_string().base.base.base) {
        root_name = c"ignoreCase_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.illegal_access_string().base.base.base) {
        root_name = c"illegal_access_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.illegal_argument_string().base.base.base) {
        root_name = c"illegal_argument_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.immutable_string().base.base.base) {
        root_name = c"immutable_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.index_string().base.base.base) {
        root_name = c"index_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.indices_string().base.base.base) {
        root_name = c"indices_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Infinity_string().base.base.base) {
        root_name = c"Infinity_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.infinity_string().base.base.base) {
        root_name = c"infinity_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.inLeapYear_string().base.base.base) {
        root_name = c"inLeapYear_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.input_string().base.base.base) {
        root_name = c"input_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.instance_members_initializer_string().base.base.base) {
        root_name = c"instance_members_initializer_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Int16Array_string().base.base.base) {
        root_name = c"Int16Array_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Int32Array_string().base.base.base) {
        root_name = c"Int32Array_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Int8Array_string().base.base.base) {
        root_name = c"Int8Array_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.isExtensible_string().base.base.base) {
        root_name = c"isExtensible_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.iso8601_string().base.base.base) {
        root_name = c"iso8601_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.isoDay_string().base.base.base) {
        root_name = c"isoDay_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.isoHour_string().base.base.base) {
        root_name = c"isoHour_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.isoMicrosecond_string().base.base.base) {
        root_name = c"isoMicrosecond_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.isoMillisecond_string().base.base.base) {
        root_name = c"isoMillisecond_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.isoMinute_string().base.base.base) {
        root_name = c"isoMinute_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.isoMonth_string().base.base.base) {
        root_name = c"isoMonth_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.isoNanosecond_string().base.base.base) {
        root_name = c"isoNanosecond_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.isoSecond_string().base.base.base) {
        root_name = c"isoSecond_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.isoYear_string().base.base.base) {
        root_name = c"isoYear_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Iterator_string().base.base.base) {
        root_name = c"Iterator_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.jsMemoryEstimate_string().base.base.base) {
        root_name = c"jsMemoryEstimate_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.jsMemoryRange_string().base.base.base) {
        root_name = c"jsMemoryRange_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.keys_string().base.base.base) {
        root_name = c"keys_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.largestUnit_string().base.base.base) {
        root_name = c"largestUnit_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.last_chunk_handling_string().base.base.base) {
        root_name = c"last_chunk_handling_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.lastIndex_string().base.base.base) {
        root_name = c"lastIndex_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.let_string().base.base.base) {
        root_name = c"let_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.line_string().base.base.base) {
        root_name = c"line_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.linear_string().base.base.base) {
        root_name = c"linear_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.LinkError_string().base.base.base) {
        root_name = c"LinkError_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.long_string().base.base.base) {
        root_name = c"long_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Map_string().base.base.base) {
        root_name = c"Map_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.MapIterator_string().base.base.base) {
        root_name = c"MapIterator_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.max_byte_length_string().base.base.base) {
        root_name = c"max_byte_length_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.medium_string().base.base.base) {
        root_name = c"medium_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.mergeFields_string().base.base.base) {
        root_name = c"mergeFields_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.message_string().base.base.base) {
        root_name = c"message_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.meta_string().base.base.base) {
        root_name = c"meta_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.microsecond_string().base.base.base) {
        root_name = c"microsecond_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.microseconds_string().base.base.base) {
        root_name = c"microseconds_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.millisecond_string().base.base.base) {
        root_name = c"millisecond_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.milliseconds_string().base.base.base) {
        root_name = c"milliseconds_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.minus_Infinity_string().base.base.base) {
        root_name = c"minus_Infinity_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.minute_string().base.base.base) {
        root_name = c"minute_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.minutes_string().base.base.base) {
        root_name = c"minutes_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Module_string().base.base.base) {
        root_name = c"Module_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.month_string().base.base.base) {
        root_name = c"month_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.monthCode_string().base.base.base) {
        root_name = c"monthCode_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.monthDayFromFields_string().base.base.base) {
        root_name = c"monthDayFromFields_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.months_string().base.base.base) {
        root_name = c"months_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.monthsInYear_string().base.base.base) {
        root_name = c"monthsInYear_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.multiline_string().base.base.base) {
        root_name = c"multiline_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.NaN_string().base.base.base) {
        root_name = c"NaN_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.nanosecond_string().base.base.base) {
        root_name = c"nanosecond_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.nanoseconds_string().base.base.base) {
        root_name = c"nanoseconds_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.narrow_string().base.base.base) {
        root_name = c"narrow_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.native_string().base.base.base) {
        root_name = c"native_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.NFC_string().base.base.base) {
        root_name = c"NFC_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.NFD_string().base.base.base) {
        root_name = c"NFD_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.NFKC_string().base.base.base) {
        root_name = c"NFKC_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.NFKD_string().base.base.base) {
        root_name = c"NFKD_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.not_equal_string().base.base.base) {
        root_name = c"not_equal_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.null_string().base.base.base) {
        root_name = c"null_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.null_to_string().base.base.base) {
        root_name = c"null_to_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Number_string().base.base.base) {
        root_name = c"Number_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.number_string().base.base.base) {
        root_name = c"number_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.number_to_string().base.base.base) {
        root_name = c"number_to_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Object_prototype_string().base.base.base) {
        root_name = c"Object_prototype_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Object_string().base.base.base) {
        root_name = c"Object_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.object_string().base.base.base) {
        root_name = c"object_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.object_to_string().base.base.base) {
        root_name = c"object_to_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.offset_string().base.base.base) {
        root_name = c"offset_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.offsetNanoseconds_string().base.base.base) {
        root_name = c"offsetNanoseconds_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ok_string().base.base.base) {
        root_name = c"ok_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.other_string().base.base.base) {
        root_name = c"other_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.overflow_string().base.base.base) {
        root_name = c"overflow_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ownKeys_string().base.base.base) {
        root_name = c"ownKeys_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.percent_string().base.base.base) {
        root_name = c"percent_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.plainDate_string().base.base.base) {
        root_name = c"plainDate_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.plainTime_string().base.base.base) {
        root_name = c"plainTime_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.position_string().base.base.base) {
        root_name = c"position_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.preventExtensions_string().base.base.base) {
        root_name = c"preventExtensions_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.private_constructor_string().base.base.base) {
        root_name = c"private_constructor_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Promise_string().base.base.base) {
        root_name = c"Promise_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.promise_string().base.base.base) {
        root_name = c"promise_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.proto_string().base.base.base) {
        root_name = c"proto_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.proxy_string().base.base.base) {
        root_name = c"proxy_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Proxy_string().base.base.base) {
        root_name = c"Proxy_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.query_colon_string().base.base.base) {
        root_name = c"query_colon_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.RangeError_string().base.base.base) {
        root_name = c"RangeError_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.raw_json_string().base.base.base) {
        root_name = c"raw_json_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.raw_string().base.base.base) {
        root_name = c"raw_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.read_string().base.base.base) {
        root_name = c"read_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ReferenceError_string().base.base.base) {
        root_name = c"ReferenceError_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ReflectGet_string().base.base.base) {
        root_name = c"ReflectGet_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ReflectHas_string().base.base.base) {
        root_name = c"ReflectHas_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.RegExp_string().base.base.base) {
        root_name = c"RegExp_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.regexp_to_string().base.base.base) {
        root_name = c"regexp_to_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.reject_string().base.base.base) {
        root_name = c"reject_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.relativeTo_string().base.base.base) {
        root_name = c"relativeTo_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.resizable_string().base.base.base) {
        root_name = c"resizable_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ResizableArrayBuffer_string().base.base.base) {
        root_name = c"ResizableArrayBuffer_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.return_string().base.base.base) {
        root_name = c"return_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.revoke_string().base.base.base) {
        root_name = c"revoke_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.roundingIncrement_string().base.base.base) {
        root_name = c"roundingIncrement_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.roundingMode_string().base.base.base) {
        root_name = c"roundingMode_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.RuntimeError_string().base.base.base) {
        root_name = c"RuntimeError_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Script_string().base.base.base) {
        root_name = c"Script_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.script_string().base.base.base) {
        root_name = c"script_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.second_string().base.base.base) {
        root_name = c"second_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.seconds_string().base.base.base) {
        root_name = c"seconds_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.sentence_string().base.base.base) {
        root_name = c"sentence_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.set_space_string().base.base.base) {
        root_name = c"set_space_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Set_string().base.base.base) {
        root_name = c"Set_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.set_string().base.base.base) {
        root_name = c"set_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.SetIterator_string().base.base.base) {
        root_name = c"SetIterator_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.setPrototypeOf_string().base.base.base) {
        root_name = c"setPrototypeOf_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.ShadowRealm_string().base.base.base) {
        root_name = c"ShadowRealm_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.SharedArrayBuffer_string().base.base.base) {
        root_name = c"SharedArrayBuffer_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.short_string().base.base.base) {
        root_name = c"short_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.sign_string().base.base.base) {
        root_name = c"sign_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.size_string().base.base.base) {
        root_name = c"size_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.smallestUnit_string().base.base.base) {
        root_name = c"smallestUnit_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.source_string().base.base.base) {
        root_name = c"source_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.sourceText_string().base.base.base) {
        root_name = c"sourceText_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.stack_string().base.base.base) {
        root_name = c"stack_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.stackTraceLimit_string().base.base.base) {
        root_name = c"stackTraceLimit_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.static_initializer_string().base.base.base) {
        root_name = c"static_initializer_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.sticky_string().base.base.base) {
        root_name = c"sticky_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.String_string().base.base.base) {
        root_name = c"String_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.string_string().base.base.base) {
        root_name = c"string_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.string_to_string().base.base.base) {
        root_name = c"string_to_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.suppressed_string().base.base.base) {
        root_name = c"suppressed_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.SuppressedError_string().base.base.base) {
        root_name = c"SuppressedError_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.SuspendError_string().base.base.base) {
        root_name = c"SuspendError_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Symbol_iterator_string().base.base.base) {
        root_name = c"Symbol_iterator_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Symbol_match_all_string().base.base.base) {
        root_name = c"Symbol_match_all_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Symbol_replace_string().base.base.base) {
        root_name = c"Symbol_replace_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.symbol_species_string().base.base.base) {
        root_name = c"symbol_species_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Symbol_species_string().base.base.base) {
        root_name = c"Symbol_species_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Symbol_split_string().base.base.base) {
        root_name = c"Symbol_split_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Symbol_string().base.base.base) {
        root_name = c"Symbol_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.symbol_string().base.base.base) {
        root_name = c"symbol_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.SyntaxError_string().base.base.base) {
        root_name = c"SyntaxError_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.target_string().base.base.base) {
        root_name = c"target_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.this_string().base.base.base) {
        root_name = c"this_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.throw_string().base.base.base) {
        root_name = c"throw_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.timed_out_string().base.base.base) {
        root_name = c"timed_out_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.timeZone_string().base.base.base) {
        root_name = c"timeZone_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.timeZoneId_string().base.base.base) {
        root_name = c"timeZoneId_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.timeZoneName_string().base.base.base) {
        root_name = c"timeZoneName_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.toJSON_string().base.base.base) {
        root_name = c"toJSON_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.toString_string().base.base.base) {
        root_name = c"toString_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.total_string().base.base.base) {
        root_name = c"total_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.true_string().base.base.base) {
        root_name = c"true_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.TypedArrayLength_string().base.base.base) {
        root_name = c"TypedArrayLength_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.TypeError_string().base.base.base) {
        root_name = c"TypeError_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Uint16Array_string().base.base.base) {
        root_name = c"Uint16Array_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Uint32Array_string().base.base.base) {
        root_name = c"Uint32Array_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Uint8Array_string().base.base.base) {
        root_name = c"Uint8Array_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.Uint8ClampedArray_string().base.base.base) {
        root_name = c"Uint8ClampedArray_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.undefined_string().base.base.base) {
        root_name = c"undefined_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.undefined_to_string().base.base.base) {
        root_name = c"undefined_to_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.unicode_string().base.base.base) {
        root_name = c"unicode_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.unicodeSets_string().base.base.base) {
        root_name = c"unicodeSets_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.unit_string().base.base.base) {
        root_name = c"unit_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.URIError_string().base.base.base) {
        root_name = c"URIError_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.UTC_string().base.base.base) {
        root_name = c"UTC_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.WeakMap_string().base.base.base) {
        root_name = c"WeakMap_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.WeakRef_string().base.base.base) {
        root_name = c"WeakRef_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.WeakSet_string().base.base.base) {
        root_name = c"WeakSet_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.WebAssemblyException_string().base.base.base) {
        root_name = c"WebAssemblyException_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.WebAssemblyModule_string().base.base.base) {
        root_name = c"WebAssemblyModule_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.week_string().base.base.base) {
        root_name = c"week_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.weekOfYear_string().base.base.base) {
        root_name = c"weekOfYear_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.weeks_string().base.base.base) {
        root_name = c"weeks_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.with_string().base.base.base) {
        root_name = c"with_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.word_string().base.base.base) {
        root_name = c"word_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.written_string().base.base.base) {
        root_name = c"written_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.year_string().base.base.base) {
        root_name = c"year_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.yearMonthFromFields_string().base.base.base) {
        root_name = c"yearMonthFromFields_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.yearOfWeek_string().base.base.base) {
        root_name = c"yearOfWeek_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.years_string().base.base.base) {
        root_name = c"years_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.not_mapped_symbol().base.base.base) {
        root_name = c"not_mapped_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.uninitialized_symbol().base.base.base) {
        root_name = c"uninitialized_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.megamorphic_symbol().base.base.base) {
        root_name = c"megamorphic_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.elements_transition_symbol().base.base.base) {
        root_name = c"elements_transition_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.mega_dom_symbol().base.base.base) {
        root_name = c"mega_dom_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.array_buffer_wasm_memory_symbol().base.base.base) {
        root_name = c"array_buffer_wasm_memory_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.call_site_info_symbol().base.base.base) {
        root_name = c"call_site_info_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.class_fields_symbol().base.base.base) {
        root_name = c"class_fields_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.class_positions_symbol().base.base.base) {
        root_name = c"class_positions_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.detached_symbol().base.base.base) {
        root_name = c"detached_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.error_end_pos_symbol().base.base.base) {
        root_name = c"error_end_pos_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.error_message_symbol().base.base.base) {
        root_name = c"error_message_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.error_script_symbol().base.base.base) {
        root_name = c"error_script_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.error_stack_symbol().base.base.base) {
        root_name = c"error_stack_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.error_start_pos_symbol().base.base.base) {
        root_name = c"error_start_pos_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.frozen_symbol().base.base.base) {
        root_name = c"frozen_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.interpreter_trampoline_symbol().base.base.base) {
        root_name = c"interpreter_trampoline_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.native_context_index_symbol().base.base.base) {
        root_name = c"native_context_index_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.nonextensible_symbol().base.base.base) {
        root_name = c"nonextensible_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.promise_debug_message_symbol().base.base.base) {
        root_name = c"promise_debug_message_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.promise_forwarding_handler_symbol().base.base.base) {
        root_name = c"promise_forwarding_handler_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.promise_handled_by_symbol().base.base.base) {
        root_name = c"promise_handled_by_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.promise_awaited_by_symbol().base.base.base) {
        root_name = c"promise_awaited_by_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.regexp_result_regexp_input_symbol().base.base.base) {
        root_name = c"regexp_result_regexp_input_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.regexp_result_regexp_last_index_symbol().base.base.base) {
        root_name = c"regexp_result_regexp_last_index_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.sealed_symbol().base.base.base) {
        root_name = c"sealed_symbol".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(roots.template_literal_function_literal_id_symbol().base.base.base)
    {
        root_name = c"template_literal_function_literal_id_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.template_literal_slot_id_symbol().base.base.base) {
        root_name = c"template_literal_slot_id_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_cross_instance_call_symbol().base.base.base) {
        root_name = c"wasm_cross_instance_call_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_exception_tag_symbol().base.base.base) {
        root_name = c"wasm_exception_tag_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_exception_values_symbol().base.base.base) {
        root_name = c"wasm_exception_values_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_uncatchable_symbol().base.base.base) {
        root_name = c"wasm_uncatchable_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_debug_proxy_cache_symbol().base.base.base) {
        root_name = c"wasm_debug_proxy_cache_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_debug_proxy_names_symbol().base.base.base) {
        root_name = c"wasm_debug_proxy_names_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.async_iterator_symbol().base.base.base) {
        root_name = c"async_iterator_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.intl_fallback_symbol().base.base.base) {
        root_name = c"intl_fallback_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.match_symbol().base.base.base) {
        root_name = c"match_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.search_symbol().base.base.base) {
        root_name = c"search_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.unscopables_symbol().base.base.base) {
        root_name = c"unscopables_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.dispose_symbol().base.base.base) {
        root_name = c"dispose_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.async_dispose_symbol().base.base.base) {
        root_name = c"async_dispose_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.has_instance_symbol().base.base.base) {
        root_name = c"has_instance_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.to_string_tag_symbol().base.base.base) {
        root_name = c"to_string_tag_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.promise_fulfill_reaction_job_task_map().base.base.base) {
        root_name = c"PromiseFulfillReactionJobTaskMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.promise_reject_reaction_job_task_map().base.base.base) {
        root_name = c"PromiseRejectReactionJobTaskMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.async_resume_task_map().base.base.base) {
        root_name = c"AsyncResumeTaskMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.callable_task_map().base.base.base) {
        root_name = c"CallableTaskMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.callback_task_map().base.base.base) {
        root_name = c"CallbackTaskMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.promise_resolve_thenable_job_task_map().base.base.base) {
        root_name = c"PromiseResolveThenableJobTaskMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.access_check_info_map().base.base.base) {
        root_name = c"AccessCheckInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.accessor_pair_map().base.base.base) {
        root_name = c"AccessorPairMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.aliased_arguments_entry_map().base.base.base) {
        root_name = c"AliasedArgumentsEntryMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.array_boilerplate_description_map().base.base.base) {
        root_name = c"ArrayBoilerplateDescriptionMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.async_generator_request_map().base.base.base) {
        root_name = c"AsyncGeneratorRequestMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.break_point_map().base.base.base) {
        root_name = c"BreakPointMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.break_point_info_map().base.base.base) {
        root_name = c"BreakPointInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.bytecode_wrapper_map().base.base.base) {
        root_name = c"BytecodeWrapperMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.call_site_info_map().base.base.base) {
        root_name = c"CallSiteInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.class_boilerplate_map().base.base.base) {
        root_name = c"ClassBoilerplateMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.class_positions_map().base.base.base) {
        root_name = c"ClassPositionsMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.code_wrapper_map().base.base.base) {
        root_name = c"CodeWrapperMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.debug_script_scope_info_map().base.base.base) {
        root_name = c"DebugScriptScopeInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.enum_cache_map().base.base.base) {
        root_name = c"EnumCacheMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.error_stack_data_map().base.base.base) {
        root_name = c"ErrorStackDataMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.for_in_enumerator_holder_map().base.base.base) {
        root_name = c"ForInEnumeratorHolderMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.function_template_rare_data_map().base.base.base) {
        root_name = c"FunctionTemplateRareDataMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.module_request_map().base.base.base) {
        root_name = c"ModuleRequestMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.promise_capability_map().base.base.base) {
        root_name = c"PromiseCapabilityMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.promise_reaction_map().base.base.base) {
        root_name = c"PromiseReactionMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.property_descriptor_object_map().base.base.base) {
        root_name = c"PropertyDescriptorObjectMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.prototype_info_map().base.base.base) {
        root_name = c"PrototypeInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.prototype_shared_closure_info_map().base.base.base) {
        root_name = c"PrototypeSharedClosureInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.regexp_boilerplate_description_map().base.base.base) {
        root_name = c"RegExpBoilerplateDescriptionMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.regexp_data_wrapper_map().base.base.base) {
        root_name = c"RegExpDataWrapperMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.script_map().base.base.base) {
        root_name = c"ScriptMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.script_or_module_map().base.base.base) {
        root_name = c"ScriptOrModuleMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.module_info_entry_map().base.base.base) {
        root_name = c"SourceTextModuleInfoEntryMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.stack_frame_info_map().base.base.base) {
        root_name = c"StackFrameInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.stack_trace_info_map().base.base.base) {
        root_name = c"StackTraceInfoMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.template_object_description_map().base.base.base) {
        root_name = c"TemplateObjectDescriptionMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.tuple2_map().base.base.base) {
        root_name = c"Tuple2Map".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.wasm_exception_tag_map().base.base.base) {
        root_name = c"WasmExceptionTagMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.allocation_site_map().base.base.base) {
        root_name = c"AllocationSiteMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.constructor_string().base.base.base) {
        root_name = c"constructor_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.next_string().base.base.base) {
        root_name = c"next_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.resolve_string().base.base.base) {
        root_name = c"resolve_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.then_string().base.base.base) {
        root_name = c"then_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.valueOf_string().base.base.base) {
        root_name = c"valueOf_string".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.iterator_symbol().base.base.base) {
        root_name = c"iterator_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.match_all_symbol().base.base.base) {
        root_name = c"match_all_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.replace_symbol().base.base.base) {
        root_name = c"replace_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.species_symbol().base.base.base) {
        root_name = c"species_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.split_symbol().base.base.base) {
        root_name = c"split_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.to_primitive_symbol().base.base.base) {
        root_name = c"to_primitive_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.is_concat_spreadable_symbol().base.base.base) {
        root_name = c"is_concat_spreadable_symbol".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.load_handler1_map().base.base.base) {
        root_name = c"LoadHandler1Map".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.load_handler2_map().base.base.base) {
        root_name = c"LoadHandler2Map".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.load_handler3_map().base.base.base) {
        root_name = c"LoadHandler3Map".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.load_handler4_map().base.base.base) {
        root_name = c"LoadHandler4Map".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.load_handler5_map().base.base.base) {
        root_name = c"LoadHandler5Map".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.store_handler0_map().base.base.base) {
        root_name = c"StoreHandler0Map".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.store_handler1_map().base.base.base) {
        root_name = c"StoreHandler1Map".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.store_handler2_map().base.base.base) {
        root_name = c"StoreHandler2Map".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.store_handler3_map().base.base.base) {
        root_name = c"StoreHandler3Map".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.external_map().base.base.base) {
        root_name = c"ExternalMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.message_object_map().base.base.base) {
        root_name = c"JSMessageObjectMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.cpp_heap_external_map().base.base.base) {
        root_name = c"CppHeapExternalMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(roots.cpp_gc_managed_base_map().base.base.base) {
        root_name = c"CppGCManagedBaseMap".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::arguments_iterator_accessor(heap).base.base) {
        root_name = c"ArgumentsIteratorAccessor".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::array_length_accessor(heap).base.base) {
        root_name = c"ArrayLengthAccessor".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::bound_function_length_accessor(heap).base.base) {
        root_name = c"BoundFunctionLengthAccessor".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::bound_function_name_accessor(heap).base.base) {
        root_name = c"BoundFunctionNameAccessor".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::function_name_accessor(heap).base.base) {
        root_name = c"FunctionNameAccessor".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::function_length_accessor(heap).base.base) {
        root_name = c"FunctionLengthAccessor".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::function_prototype_accessor(heap).base.base) {
        root_name = c"FunctionPrototypeAccessor".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::module_namespace_property_accessor(heap).base.base) {
        root_name = c"ModuleNamespaceEntryAccessor".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::string_length_accessor(heap).base.base) {
        root_name = c"StringLengthAccessor".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::value_unavailable_accessor(heap).base.base) {
        root_name = c"ValueUnavailableAccessor".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::wrapped_function_length_accessor(heap).base.base) {
        root_name = c"WrappedFunctionLengthAccessor".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::wrapped_function_name_accessor(heap).base.base) {
        root_name = c"WrappedFunctionNameAccessor".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::lazy_closure_accessor(heap).base.base) {
        root_name = c"InstantiateLazyClosureAccessor".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::empty_script(heap).base.base) {
        root_name = c"EmptyScript".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::no_elements_protector(heap).base.base) {
        root_name = c"NoElementsProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::mega_dom_protector(heap).base.base) {
        root_name = c"MegaDOMProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::no_profiling_protector(heap).base.base) {
        root_name = c"NoProfilingProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::no_undetectable_objects_protector(heap).base.base) {
        root_name = c"NoUndetectableObjectsProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::is_concat_spreadable_protector(heap).base.base) {
        root_name = c"IsConcatSpreadableProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::array_species_protector(heap).base.base) {
        root_name = c"ArraySpeciesProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::typed_array_species_protector(heap).base.base) {
        root_name = c"TypedArraySpeciesProtector".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::no_date_time_configuration_change_protector(heap).base.base)
    {
        root_name = c"NoDateTimeConfigurationChangeProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::promise_species_protector(heap).base.base) {
        root_name = c"PromiseSpeciesProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::regexp_species_protector(heap).base.base) {
        root_name = c"RegExpSpeciesProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::string_length_protector(heap).base.base) {
        root_name = c"StringLengthProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::array_iterator_protector(heap).base.base) {
        root_name = c"ArrayIteratorProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::array_buffer_detaching_protector(heap).base.base) {
        root_name = c"ArrayBufferDetachingProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::array_buffer_mutable_protector(heap).base.base) {
        root_name = c"ArrayBufferMutableProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::promise_hook_protector(heap).base.base) {
        root_name = c"PromiseHookProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::promise_resolve_protector(heap).base.base) {
        root_name = c"PromiseResolveProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::map_iterator_protector(heap).base.base) {
        root_name = c"MapIteratorProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::promise_then_protector(heap).base.base) {
        root_name = c"PromiseThenProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::set_iterator_protector(heap).base.base) {
        root_name = c"SetIteratorProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::string_iterator_protector(heap).base.base) {
        root_name = c"StringIteratorProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::string_wrapper_to_primitive_protector(heap).base.base) {
        root_name = c"StringWrapperToPrimitiveProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::number_string_not_regexp_like_protector(heap).base.base) {
        root_name = c"NumberStringNotRegexpLikeProtector".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::string_split_cache(heap).base.base) {
        root_name = c"StringSplitCache".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::regexp_multiple_cache(heap).base.base) {
        root_name = c"RegExpMultipleCache".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::regexp_match_global_atom_cache(heap).base.base) {
        root_name = c"RegExpMatchGlobalAtomCache".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::builtins_constants_table(heap).base.base) {
        root_name = c"BuiltinsConstantsTable".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::source_text_module_execute_async_module_fulfilled_sfi(heap).base.base)
    {
        root_name = c"SourceTextModuleExecuteAsyncModuleFulfilledSFI".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::source_text_module_execute_async_module_rejected_sfi(heap).base.base)
    {
        root_name = c"SourceTextModuleExecuteAsyncModuleRejectedSFI".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::async_disposable_stack_on_fulfilled_shared_fun(heap).base.base)
    {
        root_name = c"AsyncDisposableStackOnFulfilledSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::async_disposable_stack_on_rejected_shared_fun(heap).base.base)
    {
        root_name = c"AsyncDisposableStackOnRejectedSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::async_dispose_from_sync_dispose_shared_fun(heap).base.base)
    {
        root_name = c"AsyncDisposeFromSyncDisposeSharedFun".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::proxy_revoke_shared_fun(heap).base.base) {
        root_name = c"ProxyRevokeSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::async_from_sync_iterator_close_sync_and_rethrow_shared_fun(heap).base.base)
    {
        root_name = c"AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::async_function_await_reject_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncFunctionAwaitRejectClosureSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::async_function_await_resolve_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncFunctionAwaitResolveClosureSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::async_generator_await_reject_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncGeneratorAwaitRejectClosureSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::async_generator_await_resolve_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncGeneratorAwaitResolveClosureSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::async_generator_yield_with_await_resolve_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncGeneratorYieldWithAwaitResolveClosureSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::async_generator_return_closed_resolve_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncGeneratorReturnClosedResolveClosureSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::async_generator_return_closed_reject_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncGeneratorReturnClosedRejectClosureSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::async_generator_return_resolve_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncGeneratorReturnResolveClosureSharedFun".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::async_iterator_value_unwrap_shared_fun(heap).base.base) {
        root_name = c"AsyncIteratorValueUnwrapSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::array_from_async_array_like_on_fulfilled_shared_fun(heap).base.base)
    {
        root_name = c"ArrayFromAsyncArrayLikeOnFulfilledSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::array_from_async_array_like_on_rejected_shared_fun(heap).base.base)
    {
        root_name = c"ArrayFromAsyncArrayLikeOnRejectedSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::array_from_async_iterable_on_fulfilled_shared_fun(heap).base.base)
    {
        root_name = c"ArrayFromAsyncIterableOnFulfilledSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::array_from_async_iterable_on_rejected_shared_fun(heap).base.base)
    {
        root_name = c"ArrayFromAsyncIterableOnRejectedSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::promise_capability_default_resolve_shared_fun(heap).base.base)
    {
        root_name = c"PromiseCapabilityDefaultResolveSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::promise_capability_default_reject_shared_fun(heap).base.base)
    {
        root_name = c"PromiseCapabilityDefaultRejectSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::promise_get_capabilities_executor_shared_fun(heap).base.base)
    {
        root_name = c"PromiseGetCapabilitiesExecutorSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::promise_all_settled_resolve_element_closure_shared_fun(heap).base.base)
    {
        root_name = c"PromiseAllSettledResolveElementClosureSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::promise_all_settled_reject_element_closure_shared_fun(heap).base.base)
    {
        root_name = c"PromiseAllSettledRejectElementClosureSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::promise_all_resolve_element_closure_shared_fun(heap).base.base)
    {
        root_name = c"PromiseAllResolveElementClosureSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::promise_any_reject_element_closure_shared_fun(heap).base.base)
    {
        root_name = c"PromiseAnyRejectElementClosureSharedFun".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::promise_thrower_finally_shared_fun(heap).base.base) {
        root_name = c"PromiseThrowerFinallySharedFun".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::promise_value_thunk_finally_shared_fun(heap).base.base) {
        root_name = c"PromiseValueThunkFinallySharedFun".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::promise_then_finally_shared_fun(heap).base.base) {
        root_name = c"PromiseThenFinallySharedFun".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::promise_catch_finally_shared_fun(heap).base.base) {
        root_name = c"PromiseCatchFinallySharedFun".as_ptr();
    }
    if root_name.is_null()
        && object.base.op_eq_1_usize(Heap::shadow_realm_import_value_fulfilled_shared_fun(heap).base.base)
    {
        root_name = c"ShadowRealmImportValueFulfilledSharedFun".as_ptr();
    }
    if root_name.is_null()
        && object
            .base
            .op_eq_1_usize(Heap::async_iterator_prototype_async_dispose_resolve_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::empty_trusted_byte_array(heap).base.base) {
        root_name = c"EmptyTrustedByteArray".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::empty_trusted_fixed_array(heap).base.base) {
        root_name = c"EmptyTrustedFixedArray".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::empty_trusted_weak_fixed_array(heap).base.base) {
        root_name = c"EmptyTrustedWeakFixedArray".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::empty_protected_fixed_array(heap).base.base) {
        root_name = c"EmptyProtectedFixedArray".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::empty_protected_weak_fixed_array(heap).base.base) {
        root_name = c"EmptyProtectedWeakFixedArray".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::empty_wasm_dispatch_table(heap).base.base) {
        root_name = c"EmptyWasmDispatchTable".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::smi_string_cache(heap).base.base) {
        root_name = c"SmiStringCache".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::double_string_cache(heap).base.base) {
        root_name = c"DoubleStringCache".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::regexp_split_cache(heap).base.base) {
        root_name = c"RegExpSplitCache".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::cached_bigint_divisor(heap).base) {
        root_name = c"CachedBigIntDivisor".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::next_cached_bigint_divisor(heap).base) {
        root_name = c"NextCachedBigIntDivisor".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::public_symbol_table(heap).base.base) {
        root_name = c"PublicSymbolTable".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::api_symbol_table(heap).base.base) {
        root_name = c"ApiSymbolTable".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::api_private_symbol_table(heap).base.base) {
        root_name = c"ApiPrivateSymbolTable".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::script_list(heap).base.base) {
        root_name = c"ScriptList".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::materialized_objects(heap).base.base) {
        root_name = c"MaterializedObjects".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::detached_contexts(heap).base.base) {
        root_name = c"DetachedContexts".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::feedback_vectors_for_profiling_tools(heap).base) {
        root_name = c"FeedbackVectorsForProfilingTools".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::serialized_objects(heap).base) {
        root_name = c"SerializedObjects".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::serialized_global_proxy_sizes(heap).base.base) {
        root_name = c"SerializedGlobalProxySizes".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::message_listeners(heap).base.base) {
        root_name = c"MessageListeners".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::current_microtask(heap).base) {
        root_name = c"CurrentMicrotask".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::weak_refs_keep_during_job(heap).base) {
        root_name = c"WeakRefsKeepDuringJob".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::functions_marked_for_manual_optimization(heap).base) {
        root_name = c"FunctionsMarkedForManualOptimization".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::functions_marked_for_disabled_eager_inlining(heap).base) {
        root_name = c"FunctionsMarkedForDisabledEagerInlining".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::basic_block_profiling_data(heap).base.base) {
        root_name = c"BasicBlockProfilingData".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::shared_wasm_memories(heap).base.base) {
        root_name = c"SharedWasmMemories".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::locals_block_list_cache(heap).base) {
        root_name = c"DebugLocalsBlockListCache".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::js_to_wasm_wrappers(heap).base.base) {
        root_name = c"JSToWasmWrappers".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::wasm_canonical_rtts(heap).base.base) {
        root_name = c"WasmCanonicalRtts".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::wasm_shared_canonical_rtts(heap).base.base) {
        root_name = c"WasmSharedCanonicalRtts".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::error_stack_getter_fun_template(heap).base.base) {
        root_name = c"ErrorStackGetterSharedFun".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::error_stack_setter_fun_template(heap).base.base) {
        root_name = c"ErrorStackSetterSharedFun".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::last_script_id(heap).base) {
        root_name = c"LastScriptId".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::last_debugging_id(heap).base) {
        root_name = c"LastDebuggingId".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::last_stack_trace_id(heap).base) {
        root_name = c"LastStackTraceId".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::next_template_serial_number(heap).base) {
        root_name = c"NextTemplateSerialNumber".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::construct_stub_create_deopt_pc_offset(heap).base) {
        root_name = c"ConstructStubCreateDeoptPCOffset".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::construct_stub_invoke_deopt_pc_offset(heap).base) {
        root_name = c"ConstructStubInvokeDeoptPCOffset".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::deopt_pc_offset_after_adapt_shadow_stack(heap).base) {
        root_name = c"DeoptPCOffsetAfterAdaptShadowStack".as_ptr();
    }
    if root_name.is_null() && object.base.op_eq_1_usize(Heap::interpreter_entry_return_pc_offset(heap).base) {
        root_name = c"InterpreterEntryReturnPCOffset".as_ptr();
    }
    if root_name.is_null() {
        return;
    }
    PrintF__IO_FILE_ptr(
        out,
        c"    (\"%s\", 0x%05lx): (%d, \"%s\"),\n".as_ptr(),
        rt::va!(space_name, root_ptr, Map::instance_type(map.op_arrow()) as i32, root_name),
    );
}

pub unsafe fn DumpKnownObject(out: *mut _IO_FILE, heap: *mut Heap, space_name: *const i8, object: Tagged_HeapObject) {
    let roots = ReadOnlyRoots::new(heap);
    let mut root_name: *const i8 = std::ptr::null::<i8>();
    let mut root_index: RootIndex = root_index::kFirstSmiRoot;
    let root_ptr = (object.base.ptr() & (NormalPage::kPageSize - 1) as usize) as isize;
    if root_name.is_null() && object.base.SafeEquals_1(roots.undefined_value().base.base.base) {
        root_name = c"UndefinedValue".as_ptr();
        root_index = root_index::kUndefinedValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.the_hole_value().base.base.base) {
        root_name = c"TheHoleValue".as_ptr();
        root_index = root_index::kTheHoleValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.null_value().base.base.base) {
        root_name = c"NullValue".as_ptr();
        root_index = root_index::kNullValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.true_value().base.base.base) {
        root_name = c"TrueValue".as_ptr();
        root_index = root_index::kTrueValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.false_value().base.base.base) {
        root_name = c"FalseValue".as_ptr();
        root_index = root_index::kFalseValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_string().base.base.base) {
        root_name = c"empty_string".as_ptr();
        root_index = root_index::kempty_string;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.prototype_string().base.base.base) {
        root_name = c"prototype_string".as_ptr();
        root_index = root_index::kprototype_string;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.name_string().base.base.base) {
        root_name = c"name_string".as_ptr();
        root_index = root_index::kname_string;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.length_string().base.base.base) {
        root_name = c"length_string".as_ptr();
        root_index = root_index::klength_string;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.byte_array_map().base.base.base) {
        root_name = c"ByteArrayMap".as_ptr();
        root_index = root_index::kByteArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.fixed_array_map().base.base.base) {
        root_name = c"FixedArrayMap".as_ptr();
        root_index = root_index::kFixedArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.fixed_cow_array_map().base.base.base) {
        root_name = c"FixedCOWArrayMap".as_ptr();
        root_index = root_index::kFixedCOWArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.fixed_double_array_map().base.base.base) {
        root_name = c"FixedDoubleArrayMap".as_ptr();
        root_index = root_index::kFixedDoubleArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.hash_table_map().base.base.base) {
        root_name = c"HashTableMap".as_ptr();
        root_index = root_index::kHashTableMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.symbol_map().base.base.base) {
        root_name = c"SymbolMap".as_ptr();
        root_index = root_index::kSymbolMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.seq_one_byte_string_map().base.base.base) {
        root_name = c"SeqOneByteStringMap".as_ptr();
        root_index = root_index::kSeqOneByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.internalized_one_byte_string_map().base.base.base) {
        root_name = c"InternalizedOneByteStringMap".as_ptr();
        root_index = root_index::kInternalizedOneByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.shared_function_info_map().base.base.base) {
        root_name = c"SharedFunctionInfoMap".as_ptr();
        root_index = root_index::kSharedFunctionInfoMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.cell_map().base.base.base) {
        root_name = c"CellMap".as_ptr();
        root_index = root_index::kCellMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.global_property_cell_map().base.base.base) {
        root_name = c"GlobalPropertyCellMap".as_ptr();
        root_index = root_index::kGlobalPropertyCellMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.heap_number_map().base.base.base) {
        root_name = c"HeapNumberMap".as_ptr();
        root_index = root_index::kHeapNumberMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.transition_array_map().base.base.base) {
        root_name = c"TransitionArrayMap".as_ptr();
        root_index = root_index::kTransitionArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.property_array_map().base.base.base) {
        root_name = c"PropertyArrayMap".as_ptr();
        root_index = root_index::kPropertyArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.weak_fixed_array_map().base.base.base) {
        root_name = c"WeakFixedArrayMap".as_ptr();
        root_index = root_index::kWeakFixedArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_enum_cache().base.base.base) {
        root_name = c"EmptyEnumCache".as_ptr();
        root_index = root_index::kEmptyEnumCache;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_scope_info().base.base.base) {
        root_name = c"EmptyScopeInfo".as_ptr();
        root_index = root_index::kEmptyScopeInfo;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_property_array().base.base.base) {
        root_name = c"EmptyPropertyArray".as_ptr();
        root_index = root_index::kEmptyPropertyArray;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_fixed_array().base.base.base) {
        root_name = c"EmptyFixedArray".as_ptr();
        root_index = root_index::kEmptyFixedArray;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_descriptor_array().base.base.base) {
        root_name = c"EmptyDescriptorArray".as_ptr();
        root_index = root_index::kEmptyDescriptorArray;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_weak_array_list().base.base.base) {
        root_name = c"EmptyWeakArrayList".as_ptr();
        root_index = root_index::kEmptyWeakArrayList;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.invalid_prototype_validity_cell().base.base.base) {
        root_name = c"InvalidPrototypeValidityCell".as_ptr();
        root_index = root_index::kInvalidPrototypeValidityCell;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.many_closures_cell().base.base.base) {
        root_name = c"ManyClosuresCell".as_ptr();
        root_index = root_index::kManyClosuresCell;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.arguments_marker().base.base.base) {
        root_name = c"ArgumentsMarker".as_ptr();
        root_index = root_index::kArgumentsMarker;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.exception().base.base.base) {
        root_name = c"Exception".as_ptr();
        root_index = root_index::kException;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.hash_table_hole_value().base.base.base) {
        root_name = c"HashTableHoleValue".as_ptr();
        root_index = root_index::kHashTableHoleValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.optimized_out().base.base.base) {
        root_name = c"OptimizedOut".as_ptr();
        root_index = root_index::kOptimizedOut;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.promise_hole_value().base.base.base) {
        root_name = c"PromiseHoleValue".as_ptr();
        root_index = root_index::kPromiseHoleValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.property_cell_hole_value().base.base.base) {
        root_name = c"PropertyCellHoleValue".as_ptr();
        root_index = root_index::kPropertyCellHoleValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.stale_register().base.base.base) {
        root_name = c"StaleRegister".as_ptr();
        root_index = root_index::kStaleRegister;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.termination_exception().base.base.base) {
        root_name = c"TerminationException".as_ptr();
        root_index = root_index::kTerminationException;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.tdz_hole_value().base.base.base) {
        root_name = c"TdzHoleValue".as_ptr();
        root_index = root_index::kTdzHoleValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.uninitialized_value().base.base.base) {
        root_name = c"UninitializedValue".as_ptr();
        root_index = root_index::kUninitializedValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.meta_map().base.base.base) {
        root_name = c"MetaMap".as_ptr();
        root_index = root_index::kMetaMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.weak_homomorphic_fixed_array_map().base.base.base) {
        root_name = c"WeakHomomorphicFixedArrayMap".as_ptr();
        root_index = root_index::kWeakHomomorphicFixedArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.free_space_map().base.base.base) {
        root_name = c"FreeSpaceMap".as_ptr();
        root_index = root_index::kFreeSpaceMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.one_pointer_filler_map().base.base.base) {
        root_name = c"OnePointerFillerMap".as_ptr();
        root_index = root_index::kOnePointerFillerMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.two_pointer_filler_map().base.base.base) {
        root_name = c"TwoPointerFillerMap".as_ptr();
        root_index = root_index::kTwoPointerFillerMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.accessor_info_map().base.base.base) {
        root_name = c"AccessorInfoMap".as_ptr();
        root_index = root_index::kAccessorInfoMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.array_list_map().base.base.base) {
        root_name = c"ArrayListMap".as_ptr();
        root_index = root_index::kArrayListMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.bigint_map().base.base.base) {
        root_name = c"BigIntMap".as_ptr();
        root_index = root_index::kBigIntMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.closure_feedback_cell_array_map().base.base.base) {
        root_name = c"ClosureFeedbackCellArrayMap".as_ptr();
        root_index = root_index::kClosureFeedbackCellArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.context_cell_map().base.base.base) {
        root_name = c"ContextCellMap".as_ptr();
        root_index = root_index::kContextCellMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.coverage_info_map().base.base.base) {
        root_name = c"CoverageInfoMap".as_ptr();
        root_index = root_index::kCoverageInfoMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.dictionary_template_info_map().base.base.base) {
        root_name = c"DictionaryTemplateInfoMap".as_ptr();
        root_index = root_index::kDictionaryTemplateInfoMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.double_string_cache_map().base.base.base) {
        root_name = c"DoubleStringCacheMap".as_ptr();
        root_index = root_index::kDoubleStringCacheMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.feedback_metadata_map().base.base.base) {
        root_name = c"FeedbackMetadataArrayMap".as_ptr();
        root_index = root_index::kFeedbackMetadataArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.feedback_vector_map().base.base.base) {
        root_name = c"FeedbackVectorMap".as_ptr();
        root_index = root_index::kFeedbackVectorMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.foreign_map().base.base.base) {
        root_name = c"ForeignMap".as_ptr();
        root_index = root_index::kForeignMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.hash_seed_wrapper_map().base.base.base) {
        root_name = c"HashSeedWrapperMap".as_ptr();
        root_index = root_index::kHashSeedWrapperMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.function_template_info_map().base.base.base) {
        root_name = c"FunctionTemplateInfoMap".as_ptr();
        root_index = root_index::kFunctionTemplateInfoMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.global_dictionary_map().base.base.base) {
        root_name = c"GlobalDictionaryMap".as_ptr();
        root_index = root_index::kGlobalDictionaryMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.interceptor_info_map().base.base.base) {
        root_name = c"InterceptorInfoMap".as_ptr();
        root_index = root_index::kInterceptorInfoMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.many_closures_cell_map().base.base.base) {
        root_name = c"ManyClosuresCellMap".as_ptr();
        root_index = root_index::kManyClosuresCellMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.mega_dom_handler_map().base.base.base) {
        root_name = c"MegaDomHandlerMap".as_ptr();
        root_index = root_index::kMegaDomHandlerMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.module_info_map().base.base.base) {
        root_name = c"ModuleInfoMap".as_ptr();
        root_index = root_index::kModuleInfoMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.name_dictionary_map().base.base.base) {
        root_name = c"NameDictionaryMap".as_ptr();
        root_index = root_index::kNameDictionaryMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.name_to_index_hash_table_map().base.base.base) {
        root_name = c"NameToIndexHashTableMap".as_ptr();
        root_index = root_index::kNameToIndexHashTableMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.no_closures_cell_map().base.base.base) {
        root_name = c"NoClosuresCellMap".as_ptr();
        root_index = root_index::kNoClosuresCellMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.number_dictionary_map().base.base.base) {
        root_name = c"NumberDictionaryMap".as_ptr();
        root_index = root_index::kNumberDictionaryMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.object_boilerplate_description_map().base.base.base) {
        root_name = c"ObjectBoilerplateDescriptionMap".as_ptr();
        root_index = root_index::kObjectBoilerplateDescriptionMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.object_template_info_map().base.base.base) {
        root_name = c"ObjectTemplateInfoMap".as_ptr();
        root_index = root_index::kObjectTemplateInfoMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.one_closure_cell_map().base.base.base) {
        root_name = c"OneClosureCellMap".as_ptr();
        root_index = root_index::kOneClosureCellMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.ordered_hash_map_map().base.base.base) {
        root_name = c"OrderedHashMapMap".as_ptr();
        root_index = root_index::kOrderedHashMapMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.ordered_hash_set_map().base.base.base) {
        root_name = c"OrderedHashSetMap".as_ptr();
        root_index = root_index::kOrderedHashSetMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.ordered_name_dictionary_map().base.base.base) {
        root_name = c"OrderedNameDictionaryMap".as_ptr();
        root_index = root_index::kOrderedNameDictionaryMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.preparse_data_map().base.base.base) {
        root_name = c"PreparseDataMap".as_ptr();
        root_index = root_index::kPreparseDataMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.regexp_match_info_map().base.base.base) {
        root_name = c"RegExpMatchInfoMap".as_ptr();
        root_index = root_index::kRegExpMatchInfoMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.registered_symbol_table_map().base.base.base) {
        root_name = c"RegisteredSymbolTableMap".as_ptr();
        root_index = root_index::kRegisteredSymbolTableMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.scope_info_map().base.base.base) {
        root_name = c"ScopeInfoMap".as_ptr();
        root_index = root_index::kScopeInfoMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.script_context_table_map().base.base.base) {
        root_name = c"ScriptContextTableMap".as_ptr();
        root_index = root_index::kScriptContextTableMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.sloppy_arguments_elements_map().base.base.base) {
        root_name = c"SloppyArgumentsElementsMap".as_ptr();
        root_index = root_index::kSloppyArgumentsElementsMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.simple_name_dictionary_map().base.base.base) {
        root_name = c"SimpleNameDictionaryMap".as_ptr();
        root_index = root_index::kSimpleNameDictionaryMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.simple_number_dictionary_map().base.base.base) {
        root_name = c"SimpleNumberDictionaryMap".as_ptr();
        root_index = root_index::kSimpleNumberDictionaryMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.small_ordered_hash_map_map().base.base.base) {
        root_name = c"SmallOrderedHashMapMap".as_ptr();
        root_index = root_index::kSmallOrderedHashMapMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.small_ordered_hash_set_map().base.base.base) {
        root_name = c"SmallOrderedHashSetMap".as_ptr();
        root_index = root_index::kSmallOrderedHashSetMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.small_ordered_name_dictionary_map().base.base.base) {
        root_name = c"SmallOrderedNameDictionaryMap".as_ptr();
        root_index = root_index::kSmallOrderedNameDictionaryMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.source_text_module_map().base.base.base) {
        root_name = c"SourceTextModuleMap".as_ptr();
        root_index = root_index::kSourceTextModuleMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.swiss_name_dictionary_map().base.base.base) {
        root_name = c"SwissNameDictionaryMap".as_ptr();
        root_index = root_index::kSwissNameDictionaryMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.synthetic_module_map().base.base.base) {
        root_name = c"SyntheticModuleMap".as_ptr();
        root_index = root_index::kSyntheticModuleMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_func_ref_map().base.base.base) {
        root_name = c"WasmFuncRefMap".as_ptr();
        root_index = root_index::kWasmFuncRefMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_null_map().base.base.base) {
        root_name = c"WasmNullMap".as_ptr();
        root_index = root_index::kWasmNullMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_resume_data_map().base.base.base) {
        root_name = c"WasmResumeDataMap".as_ptr();
        root_index = root_index::kWasmResumeDataMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_continuation_object_map().base.base.base) {
        root_name = c"WasmContinuationObjectMap".as_ptr();
        root_index = root_index::kWasmContinuationObjectMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_stack_object_map().base.base.base) {
        root_name = c"WasmStackObjectMap".as_ptr();
        root_index = root_index::kWasmStackObjectMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_type_info_map().base.base.base) {
        root_name = c"WasmTypeInfoMap".as_ptr();
        root_index = root_index::kWasmTypeInfoMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.weak_array_list_map().base.base.base) {
        root_name = c"WeakArrayListMap".as_ptr();
        root_index = root_index::kWeakArrayListMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.ephemeron_hash_table_map().base.base.base) {
        root_name = c"EphemeronHashTableMap".as_ptr();
        root_index = root_index::kEphemeronHashTableMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.embedder_data_array_map().base.base.base) {
        root_name = c"EmbedderDataArrayMap".as_ptr();
        root_index = root_index::kEmbedderDataArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.weak_cell_map().base.base.base) {
        root_name = c"WeakCellMap".as_ptr();
        root_index = root_index::kWeakCellMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.uninitialized_heap_number_map().base.base.base) {
        root_name = c"UninitializedHeapNumberMap".as_ptr();
        root_index = root_index::kUninitializedHeapNumberMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.atom_regexp_data_map().base.base.base) {
        root_name = c"AtomRegExpDataMap".as_ptr();
        root_index = root_index::kAtomRegExpDataMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.code_map().base.base.base) {
        root_name = c"CodeMap".as_ptr();
        root_index = root_index::kCodeMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.debug_info_map().base.base.base) {
        root_name = c"DebugInfoMap".as_ptr();
        root_index = root_index::kDebugInfoMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.instruction_stream_map().base.base.base) {
        root_name = c"InstructionStreamMap".as_ptr();
        root_index = root_index::kInstructionStreamMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.interpreter_data_map().base.base.base) {
        root_name = c"InterpreterDataMap".as_ptr();
        root_index = root_index::kInterpreterDataMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.ir_regexp_data_map().base.base.base) {
        root_name = c"IrRegExpDataMap".as_ptr();
        root_index = root_index::kIrRegExpDataMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.protected_fixed_array_map().base.base.base) {
        root_name = c"ProtectedFixedArrayMap".as_ptr();
        root_index = root_index::kProtectedFixedArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.protected_weak_fixed_array_map().base.base.base) {
        root_name = c"ProtectedWeakFixedArrayMap".as_ptr();
        root_index = root_index::kProtectedWeakFixedArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.regexp_data_map().base.base.base) {
        root_name = c"RegExpDataMap".as_ptr();
        root_index = root_index::kRegExpDataMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.shared_function_info_wrapper_map().base.base.base) {
        root_name = c"SharedFunctionInfoWrapperMap".as_ptr();
        root_index = root_index::kSharedFunctionInfoWrapperMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.trusted_foreign_map().base.base.base) {
        root_name = c"TrustedForeignMap".as_ptr();
        root_index = root_index::kTrustedForeignMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.trusted_weak_fixed_array_map().base.base.base) {
        root_name = c"TrustedWeakFixedArrayMap".as_ptr();
        root_index = root_index::kTrustedWeakFixedArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_capi_function_data_map().base.base.base) {
        root_name = c"WasmCapiFunctionDataMap".as_ptr();
        root_index = root_index::kWasmCapiFunctionDataMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_dispatch_table_map().base.base.base) {
        root_name = c"WasmDispatchTableMap".as_ptr();
        root_index = root_index::kWasmDispatchTableMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_dispatch_table_for_imports_map().base.base.base) {
        root_name = c"WasmDispatchTableForImportsMap".as_ptr();
        root_index = root_index::kWasmDispatchTableForImportsMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_exported_function_data_map().base.base.base) {
        root_name = c"WasmExportedFunctionDataMap".as_ptr();
        root_index = root_index::kWasmExportedFunctionDataMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_import_data_map().base.base.base) {
        root_name = c"WasmImportDataMap".as_ptr();
        root_index = root_index::kWasmImportDataMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_internal_function_map().base.base.base) {
        root_name = c"WasmInternalFunctionMap".as_ptr();
        root_index = root_index::kWasmInternalFunctionMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_suspender_object_map().base.base.base) {
        root_name = c"WasmSuspenderObjectMap".as_ptr();
        root_index = root_index::kWasmSuspenderObjectMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_trusted_instance_data_map().base.base.base) {
        root_name = c"WasmTrustedInstanceDataMap".as_ptr();
        root_index = root_index::kWasmTrustedInstanceDataMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.bytecode_array_map().base.base.base) {
        root_name = c"BytecodeArrayMap".as_ptr();
        root_index = root_index::kBytecodeArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.trusted_byte_array_map().base.base.base) {
        root_name = c"TrustedByteArrayMap".as_ptr();
        root_index = root_index::kTrustedByteArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.trusted_fixed_array_map().base.base.base) {
        root_name = c"TrustedFixedArrayMap".as_ptr();
        root_index = root_index::kTrustedFixedArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.uncompiled_data_without_preparse_data_map().base.base.base)
    {
        root_name = c"UncompiledDataWithoutPreparseDataMap".as_ptr();
        root_index = root_index::kUncompiledDataWithoutPreparseDataMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.uncompiled_data_with_preparse_data_map().base.base.base) {
        root_name = c"UncompiledDataWithPreparseDataMap".as_ptr();
        root_index = root_index::kUncompiledDataWithPreparseDataMap;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(roots.uncompiled_data_without_preparse_data_with_job_map().base.base.base)
    {
        root_name = c"UncompiledDataWithoutPreparseDataWithJobMap".as_ptr();
        root_index = root_index::kUncompiledDataWithoutPreparseDataWithJobMap;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(roots.uncompiled_data_with_preparse_data_and_job_map().base.base.base)
    {
        root_name = c"UncompiledDataWithPreparseDataAndJobMap".as_ptr();
        root_index = root_index::kUncompiledDataWithPreparseDataAndJobMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.seq_two_byte_string_map().base.base.base) {
        root_name = c"SeqTwoByteStringMap".as_ptr();
        root_index = root_index::kSeqTwoByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.cons_two_byte_string_map().base.base.base) {
        root_name = c"ConsTwoByteStringMap".as_ptr();
        root_index = root_index::kConsTwoByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.cons_one_byte_string_map().base.base.base) {
        root_name = c"ConsOneByteStringMap".as_ptr();
        root_index = root_index::kConsOneByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.thin_two_byte_string_map().base.base.base) {
        root_name = c"ThinTwoByteStringMap".as_ptr();
        root_index = root_index::kThinTwoByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.thin_one_byte_string_map().base.base.base) {
        root_name = c"ThinOneByteStringMap".as_ptr();
        root_index = root_index::kThinOneByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.sliced_two_byte_string_map().base.base.base) {
        root_name = c"SlicedTwoByteStringMap".as_ptr();
        root_index = root_index::kSlicedTwoByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.sliced_one_byte_string_map().base.base.base) {
        root_name = c"SlicedOneByteStringMap".as_ptr();
        root_index = root_index::kSlicedOneByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.external_two_byte_string_map().base.base.base) {
        root_name = c"ExternalTwoByteStringMap".as_ptr();
        root_index = root_index::kExternalTwoByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.external_one_byte_string_map().base.base.base) {
        root_name = c"ExternalOneByteStringMap".as_ptr();
        root_index = root_index::kExternalOneByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.internalized_two_byte_string_map().base.base.base) {
        root_name = c"InternalizedTwoByteStringMap".as_ptr();
        root_index = root_index::kInternalizedTwoByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.external_internalized_two_byte_string_map().base.base.base)
    {
        root_name = c"ExternalInternalizedTwoByteStringMap".as_ptr();
        root_index = root_index::kExternalInternalizedTwoByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.external_internalized_one_byte_string_map().base.base.base)
    {
        root_name = c"ExternalInternalizedOneByteStringMap".as_ptr();
        root_index = root_index::kExternalInternalizedOneByteStringMap;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(roots.uncached_external_internalized_two_byte_string_map().base.base.base)
    {
        root_name = c"UncachedExternalInternalizedTwoByteStringMap".as_ptr();
        root_index = root_index::kUncachedExternalInternalizedTwoByteStringMap;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(roots.uncached_external_internalized_one_byte_string_map().base.base.base)
    {
        root_name = c"UncachedExternalInternalizedOneByteStringMap".as_ptr();
        root_index = root_index::kUncachedExternalInternalizedOneByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.uncached_external_two_byte_string_map().base.base.base) {
        root_name = c"UncachedExternalTwoByteStringMap".as_ptr();
        root_index = root_index::kUncachedExternalTwoByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.uncached_external_one_byte_string_map().base.base.base) {
        root_name = c"UncachedExternalOneByteStringMap".as_ptr();
        root_index = root_index::kUncachedExternalOneByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.shared_seq_one_byte_string_map().base.base.base) {
        root_name = c"SharedSeqOneByteStringMap".as_ptr();
        root_index = root_index::kSharedSeqOneByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.shared_seq_two_byte_string_map().base.base.base) {
        root_name = c"SharedSeqTwoByteStringMap".as_ptr();
        root_index = root_index::kSharedSeqTwoByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.shared_external_one_byte_string_map().base.base.base) {
        root_name = c"SharedExternalOneByteStringMap".as_ptr();
        root_index = root_index::kSharedExternalOneByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.shared_external_two_byte_string_map().base.base.base) {
        root_name = c"SharedExternalTwoByteStringMap".as_ptr();
        root_index = root_index::kSharedExternalTwoByteStringMap;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(roots.shared_uncached_external_one_byte_string_map().base.base.base)
    {
        root_name = c"SharedUncachedExternalOneByteStringMap".as_ptr();
        root_index = root_index::kSharedUncachedExternalOneByteStringMap;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(roots.shared_uncached_external_two_byte_string_map().base.base.base)
    {
        root_name = c"SharedUncachedExternalTwoByteStringMap".as_ptr();
        root_index = root_index::kSharedUncachedExternalTwoByteStringMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.undefined_map().base.base.base) {
        root_name = c"UndefinedMap".as_ptr();
        root_index = root_index::kUndefinedMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.null_map().base.base.base) {
        root_name = c"NullMap".as_ptr();
        root_index = root_index::kNullMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.boolean_map().base.base.base) {
        root_name = c"BooleanMap".as_ptr();
        root_index = root_index::kBooleanMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.hole_map().base.base.base) {
        root_name = c"HoleMap".as_ptr();
        root_index = root_index::kHoleMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.descriptor_array_map().base.base.base) {
        root_name = c"DescriptorArrayMap".as_ptr();
        root_index = root_index::kDescriptorArrayMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.on_heap_basic_block_profiler_data_map().base.base.base) {
        root_name = c"OnHeapBasicBlockProfilerDataMap".as_ptr();
        root_index = root_index::kOnHeapBasicBlockProfilerDataMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.turbofan_bitset_type_map().base.base.base) {
        root_name = c"TurbofanBitsetTypeMap".as_ptr();
        root_index = root_index::kTurbofanBitsetTypeMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.turbofan_union_type_map().base.base.base) {
        root_name = c"TurbofanUnionTypeMap".as_ptr();
        root_index = root_index::kTurbofanUnionTypeMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.turbofan_range_type_map().base.base.base) {
        root_name = c"TurbofanRangeTypeMap".as_ptr();
        root_index = root_index::kTurbofanRangeTypeMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.turbofan_heap_constant_type_map().base.base.base) {
        root_name = c"TurbofanHeapConstantTypeMap".as_ptr();
        root_index = root_index::kTurbofanHeapConstantTypeMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.turbofan_other_number_constant_type_map().base.base.base) {
        root_name = c"TurbofanOtherNumberConstantTypeMap".as_ptr();
        root_index = root_index::kTurbofanOtherNumberConstantTypeMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.turboshaft_word32range_type_map().base.base.base) {
        root_name = c"TurboshaftWord32RangeTypeMap".as_ptr();
        root_index = root_index::kTurboshaftWord32RangeTypeMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.turboshaft_word32set_type_map().base.base.base) {
        root_name = c"TurboshaftWord32SetTypeMap".as_ptr();
        root_index = root_index::kTurboshaftWord32SetTypeMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.turboshaft_word64range_type_map().base.base.base) {
        root_name = c"TurboshaftWord64RangeTypeMap".as_ptr();
        root_index = root_index::kTurboshaftWord64RangeTypeMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.turboshaft_word64set_type_map().base.base.base) {
        root_name = c"TurboshaftWord64SetTypeMap".as_ptr();
        root_index = root_index::kTurboshaftWord64SetTypeMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.turboshaft_float64range_type_map().base.base.base) {
        root_name = c"TurboshaftFloat64RangeTypeMap".as_ptr();
        root_index = root_index::kTurboshaftFloat64RangeTypeMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.turboshaft_float64set_type_map().base.base.base) {
        root_name = c"TurboshaftFloat64SetTypeMap".as_ptr();
        root_index = root_index::kTurboshaftFloat64SetTypeMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.sort_state_map().base.base.base) {
        root_name = c"SortStateMap".as_ptr();
        root_index = root_index::kSortStateMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_fast_api_call_data_map().base.base.base) {
        root_name = c"WasmFastApiCallDataMap".as_ptr();
        root_index = root_index::kWasmFastApiCallDataMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_string_view_iter_map().base.base.base) {
        root_name = c"WasmStringViewIterMap".as_ptr();
        root_index = root_index::kWasmStringViewIterMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_byte_array().base.base.base) {
        root_name = c"EmptyByteArray".as_ptr();
        root_index = root_index::kEmptyByteArray;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_object_boilerplate_description().base.base.base) {
        root_name = c"EmptyObjectBoilerplateDescription".as_ptr();
        root_index = root_index::kEmptyObjectBoilerplateDescription;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_array_boilerplate_description().base.base.base) {
        root_name = c"EmptyArrayBoilerplateDescription".as_ptr();
        root_index = root_index::kEmptyArrayBoilerplateDescription;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_closure_feedback_cell_array().base.base.base) {
        root_name = c"EmptyClosureFeedbackCellArray".as_ptr();
        root_index = root_index::kEmptyClosureFeedbackCellArray;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_slow_element_dictionary().base.base.base) {
        root_name = c"EmptySlowElementDictionary".as_ptr();
        root_index = root_index::kEmptySlowElementDictionary;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_ordered_hash_map().base.base.base) {
        root_name = c"EmptyOrderedHashMap".as_ptr();
        root_index = root_index::kEmptyOrderedHashMap;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_ordered_hash_set().base.base.base) {
        root_name = c"EmptyOrderedHashSet".as_ptr();
        root_index = root_index::kEmptyOrderedHashSet;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_feedback_metadata().base.base.base) {
        root_name = c"EmptyFeedbackMetadata".as_ptr();
        root_index = root_index::kEmptyFeedbackMetadata;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_property_dictionary().base.base.base) {
        root_name = c"EmptyPropertyDictionary".as_ptr();
        root_index = root_index::kEmptyPropertyDictionary;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_ordered_property_dictionary().base.base.base) {
        root_name = c"EmptyOrderedPropertyDictionary".as_ptr();
        root_index = root_index::kEmptyOrderedPropertyDictionary;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_swiss_property_dictionary().base.base.base) {
        root_name = c"EmptySwissPropertyDictionary".as_ptr();
        root_index = root_index::kEmptySwissPropertyDictionary;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.noop_named_interceptor_info().base.base.base) {
        root_name = c"NoOpNamedInterceptorInfo".as_ptr();
        root_index = root_index::kNoOpNamedInterceptorInfo;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.noop_indexed_interceptor_info().base.base.base) {
        root_name = c"NoOpIndexedInterceptorInfo".as_ptr();
        root_index = root_index::kNoOpIndexedInterceptorInfo;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_array_list().base.base.base) {
        root_name = c"EmptyArrayList".as_ptr();
        root_index = root_index::kEmptyArrayList;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_weak_fixed_array().base.base.base) {
        root_name = c"EmptyWeakFixedArray".as_ptr();
        root_index = root_index::kEmptyWeakFixedArray;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.nan_value().base.base.base) {
        root_name = c"NanValue".as_ptr();
        root_index = root_index::kNanValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.undefined_nan_value().base.base.base) {
        root_name = c"UndefinedNanValue".as_ptr();
        root_index = root_index::kUndefinedNanValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.hole_nan_value().base.base.base) {
        root_name = c"HoleNanValue".as_ptr();
        root_index = root_index::kHoleNanValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.infinity_value().base.base.base) {
        root_name = c"InfinityValue".as_ptr();
        root_index = root_index::kInfinityValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.minus_zero_value().base.base.base) {
        root_name = c"MinusZeroValue".as_ptr();
        root_index = root_index::kMinusZeroValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.minus_infinity_value().base.base.base) {
        root_name = c"MinusInfinityValue".as_ptr();
        root_index = root_index::kMinusInfinityValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.max_safe_integer().base.base.base) {
        root_name = c"MaxSafeInteger".as_ptr();
        root_index = root_index::kMaxSafeInteger;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.max_uint_32().base.base.base) {
        root_name = c"MaxUInt32".as_ptr();
        root_index = root_index::kMaxUInt32;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.smi_min_value().base.base.base) {
        root_name = c"SmiMinValue".as_ptr();
        root_index = root_index::kSmiMinValue;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.smi_max_value_plus_one().base.base.base) {
        root_name = c"SmiMaxValuePlusOne".as_ptr();
        root_index = root_index::kSmiMaxValuePlusOne;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.self_reference_marker().base.base.base) {
        root_name = c"SelfReferenceMarker".as_ptr();
        root_index = root_index::kSelfReferenceMarker;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.basic_block_counters_marker().base.base.base) {
        root_name = c"BasicBlockCountersMarker".as_ptr();
        root_index = root_index::kBasicBlockCountersMarker;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.global_this_binding_scope_info().base.base.base) {
        root_name = c"GlobalThisBindingScopeInfo".as_ptr();
        root_index = root_index::kGlobalThisBindingScopeInfo;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_function_scope_info().base.base.base) {
        root_name = c"EmptyFunctionScopeInfo".as_ptr();
        root_index = root_index::kEmptyFunctionScopeInfo;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.native_scope_info().base.base.base) {
        root_name = c"NativeScopeInfo".as_ptr();
        root_index = root_index::kNativeScopeInfo;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.shadow_realm_scope_info().base.base.base) {
        root_name = c"ShadowRealmScopeInfo".as_ptr();
        root_index = root_index::kShadowRealmScopeInfo;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.empty_symbol_table().base.base.base) {
        root_name = c"EmptySymbolTable".as_ptr();
        root_index = root_index::kEmptySymbolTable;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.undefined_context_cell().base.base.base) {
        root_name = c"UndefinedContextCell".as_ptr();
        root_index = root_index::kUndefinedContextCell;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.hash_seed().base.base.base) {
        root_name = c"HashSeed".as_ptr();
        root_index = root_index::kHashSeed;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.preallocated_number_string_table().base.base.base) {
        root_name = c"PreallocatedNumberStringTable".as_ptr();
        root_index = root_index::kPreallocatedNumberStringTable;
    }
    if root_name.is_null() && object.base.SafeEquals_1(roots.wasm_null().base.base.base) {
        root_name = c"WasmNull".as_ptr();
        root_index = root_index::kWasmNull;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::arguments_iterator_accessor(heap).base.base) {
        root_name = c"ArgumentsIteratorAccessor".as_ptr();
        root_index = root_index::kArgumentsIteratorAccessor;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::array_length_accessor(heap).base.base) {
        root_name = c"ArrayLengthAccessor".as_ptr();
        root_index = root_index::kArrayLengthAccessor;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::bound_function_length_accessor(heap).base.base) {
        root_name = c"BoundFunctionLengthAccessor".as_ptr();
        root_index = root_index::kBoundFunctionLengthAccessor;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::bound_function_name_accessor(heap).base.base) {
        root_name = c"BoundFunctionNameAccessor".as_ptr();
        root_index = root_index::kBoundFunctionNameAccessor;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::function_name_accessor(heap).base.base) {
        root_name = c"FunctionNameAccessor".as_ptr();
        root_index = root_index::kFunctionNameAccessor;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::function_length_accessor(heap).base.base) {
        root_name = c"FunctionLengthAccessor".as_ptr();
        root_index = root_index::kFunctionLengthAccessor;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::function_prototype_accessor(heap).base.base) {
        root_name = c"FunctionPrototypeAccessor".as_ptr();
        root_index = root_index::kFunctionPrototypeAccessor;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::module_namespace_property_accessor(heap).base.base) {
        root_name = c"ModuleNamespaceEntryAccessor".as_ptr();
        root_index = root_index::kModuleNamespaceEntryAccessor;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::string_length_accessor(heap).base.base) {
        root_name = c"StringLengthAccessor".as_ptr();
        root_index = root_index::kStringLengthAccessor;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::value_unavailable_accessor(heap).base.base) {
        root_name = c"ValueUnavailableAccessor".as_ptr();
        root_index = root_index::kValueUnavailableAccessor;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::wrapped_function_length_accessor(heap).base.base) {
        root_name = c"WrappedFunctionLengthAccessor".as_ptr();
        root_index = root_index::kWrappedFunctionLengthAccessor;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::wrapped_function_name_accessor(heap).base.base) {
        root_name = c"WrappedFunctionNameAccessor".as_ptr();
        root_index = root_index::kWrappedFunctionNameAccessor;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::lazy_closure_accessor(heap).base.base) {
        root_name = c"InstantiateLazyClosureAccessor".as_ptr();
        root_index = root_index::kInstantiateLazyClosureAccessor;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::empty_script(heap).base.base) {
        root_name = c"EmptyScript".as_ptr();
        root_index = root_index::kEmptyScript;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::no_elements_protector(heap).base.base) {
        root_name = c"NoElementsProtector".as_ptr();
        root_index = root_index::kNoElementsProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::mega_dom_protector(heap).base.base) {
        root_name = c"MegaDOMProtector".as_ptr();
        root_index = root_index::kMegaDOMProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::no_profiling_protector(heap).base.base) {
        root_name = c"NoProfilingProtector".as_ptr();
        root_index = root_index::kNoProfilingProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::no_undetectable_objects_protector(heap).base.base) {
        root_name = c"NoUndetectableObjectsProtector".as_ptr();
        root_index = root_index::kNoUndetectableObjectsProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::is_concat_spreadable_protector(heap).base.base) {
        root_name = c"IsConcatSpreadableProtector".as_ptr();
        root_index = root_index::kIsConcatSpreadableProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::array_species_protector(heap).base.base) {
        root_name = c"ArraySpeciesProtector".as_ptr();
        root_index = root_index::kArraySpeciesProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::typed_array_species_protector(heap).base.base) {
        root_name = c"TypedArraySpeciesProtector".as_ptr();
        root_index = root_index::kTypedArraySpeciesProtector;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::no_date_time_configuration_change_protector(heap).base.base)
    {
        root_name = c"NoDateTimeConfigurationChangeProtector".as_ptr();
        root_index = root_index::kNoDateTimeConfigurationChangeProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::promise_species_protector(heap).base.base) {
        root_name = c"PromiseSpeciesProtector".as_ptr();
        root_index = root_index::kPromiseSpeciesProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::regexp_species_protector(heap).base.base) {
        root_name = c"RegExpSpeciesProtector".as_ptr();
        root_index = root_index::kRegExpSpeciesProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::string_length_protector(heap).base.base) {
        root_name = c"StringLengthProtector".as_ptr();
        root_index = root_index::kStringLengthProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::array_iterator_protector(heap).base.base) {
        root_name = c"ArrayIteratorProtector".as_ptr();
        root_index = root_index::kArrayIteratorProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::array_buffer_detaching_protector(heap).base.base) {
        root_name = c"ArrayBufferDetachingProtector".as_ptr();
        root_index = root_index::kArrayBufferDetachingProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::array_buffer_mutable_protector(heap).base.base) {
        root_name = c"ArrayBufferMutableProtector".as_ptr();
        root_index = root_index::kArrayBufferMutableProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::promise_hook_protector(heap).base.base) {
        root_name = c"PromiseHookProtector".as_ptr();
        root_index = root_index::kPromiseHookProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::promise_resolve_protector(heap).base.base) {
        root_name = c"PromiseResolveProtector".as_ptr();
        root_index = root_index::kPromiseResolveProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::map_iterator_protector(heap).base.base) {
        root_name = c"MapIteratorProtector".as_ptr();
        root_index = root_index::kMapIteratorProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::promise_then_protector(heap).base.base) {
        root_name = c"PromiseThenProtector".as_ptr();
        root_index = root_index::kPromiseThenProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::set_iterator_protector(heap).base.base) {
        root_name = c"SetIteratorProtector".as_ptr();
        root_index = root_index::kSetIteratorProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::string_iterator_protector(heap).base.base) {
        root_name = c"StringIteratorProtector".as_ptr();
        root_index = root_index::kStringIteratorProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::string_wrapper_to_primitive_protector(heap).base.base) {
        root_name = c"StringWrapperToPrimitiveProtector".as_ptr();
        root_index = root_index::kStringWrapperToPrimitiveProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::number_string_not_regexp_like_protector(heap).base.base) {
        root_name = c"NumberStringNotRegexpLikeProtector".as_ptr();
        root_index = root_index::kNumberStringNotRegexpLikeProtector;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::string_split_cache(heap).base.base) {
        root_name = c"StringSplitCache".as_ptr();
        root_index = root_index::kStringSplitCache;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::regexp_multiple_cache(heap).base.base) {
        root_name = c"RegExpMultipleCache".as_ptr();
        root_index = root_index::kRegExpMultipleCache;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::regexp_match_global_atom_cache(heap).base.base) {
        root_name = c"RegExpMatchGlobalAtomCache".as_ptr();
        root_index = root_index::kRegExpMatchGlobalAtomCache;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::builtins_constants_table(heap).base.base) {
        root_name = c"BuiltinsConstantsTable".as_ptr();
        root_index = root_index::kBuiltinsConstantsTable;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::source_text_module_execute_async_module_fulfilled_sfi(heap).base.base)
    {
        root_name = c"SourceTextModuleExecuteAsyncModuleFulfilledSFI".as_ptr();
        root_index = root_index::kSourceTextModuleExecuteAsyncModuleFulfilledSFI;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::source_text_module_execute_async_module_rejected_sfi(heap).base.base)
    {
        root_name = c"SourceTextModuleExecuteAsyncModuleRejectedSFI".as_ptr();
        root_index = root_index::kSourceTextModuleExecuteAsyncModuleRejectedSFI;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::async_disposable_stack_on_fulfilled_shared_fun(heap).base.base)
    {
        root_name = c"AsyncDisposableStackOnFulfilledSharedFun".as_ptr();
        root_index = root_index::kAsyncDisposableStackOnFulfilledSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::async_disposable_stack_on_rejected_shared_fun(heap).base.base)
    {
        root_name = c"AsyncDisposableStackOnRejectedSharedFun".as_ptr();
        root_index = root_index::kAsyncDisposableStackOnRejectedSharedFun;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::async_dispose_from_sync_dispose_shared_fun(heap).base.base)
    {
        root_name = c"AsyncDisposeFromSyncDisposeSharedFun".as_ptr();
        root_index = root_index::kAsyncDisposeFromSyncDisposeSharedFun;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::proxy_revoke_shared_fun(heap).base.base) {
        root_name = c"ProxyRevokeSharedFun".as_ptr();
        root_index = root_index::kProxyRevokeSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::async_from_sync_iterator_close_sync_and_rethrow_shared_fun(heap).base.base)
    {
        root_name = c"AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun".as_ptr();
        root_index = root_index::kAsyncFromSyncIteratorCloseSyncAndRethrowSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::async_function_await_reject_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncFunctionAwaitRejectClosureSharedFun".as_ptr();
        root_index = root_index::kAsyncFunctionAwaitRejectClosureSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::async_function_await_resolve_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncFunctionAwaitResolveClosureSharedFun".as_ptr();
        root_index = root_index::kAsyncFunctionAwaitResolveClosureSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::async_generator_await_reject_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncGeneratorAwaitRejectClosureSharedFun".as_ptr();
        root_index = root_index::kAsyncGeneratorAwaitRejectClosureSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::async_generator_await_resolve_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncGeneratorAwaitResolveClosureSharedFun".as_ptr();
        root_index = root_index::kAsyncGeneratorAwaitResolveClosureSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::async_generator_yield_with_await_resolve_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncGeneratorYieldWithAwaitResolveClosureSharedFun".as_ptr();
        root_index = root_index::kAsyncGeneratorYieldWithAwaitResolveClosureSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::async_generator_return_closed_resolve_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncGeneratorReturnClosedResolveClosureSharedFun".as_ptr();
        root_index = root_index::kAsyncGeneratorReturnClosedResolveClosureSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::async_generator_return_closed_reject_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncGeneratorReturnClosedRejectClosureSharedFun".as_ptr();
        root_index = root_index::kAsyncGeneratorReturnClosedRejectClosureSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::async_generator_return_resolve_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncGeneratorReturnResolveClosureSharedFun".as_ptr();
        root_index = root_index::kAsyncGeneratorReturnResolveClosureSharedFun;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::async_iterator_value_unwrap_shared_fun(heap).base.base) {
        root_name = c"AsyncIteratorValueUnwrapSharedFun".as_ptr();
        root_index = root_index::kAsyncIteratorValueUnwrapSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::array_from_async_array_like_on_fulfilled_shared_fun(heap).base.base)
    {
        root_name = c"ArrayFromAsyncArrayLikeOnFulfilledSharedFun".as_ptr();
        root_index = root_index::kArrayFromAsyncArrayLikeOnFulfilledSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::array_from_async_array_like_on_rejected_shared_fun(heap).base.base)
    {
        root_name = c"ArrayFromAsyncArrayLikeOnRejectedSharedFun".as_ptr();
        root_index = root_index::kArrayFromAsyncArrayLikeOnRejectedSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::array_from_async_iterable_on_fulfilled_shared_fun(heap).base.base)
    {
        root_name = c"ArrayFromAsyncIterableOnFulfilledSharedFun".as_ptr();
        root_index = root_index::kArrayFromAsyncIterableOnFulfilledSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::array_from_async_iterable_on_rejected_shared_fun(heap).base.base)
    {
        root_name = c"ArrayFromAsyncIterableOnRejectedSharedFun".as_ptr();
        root_index = root_index::kArrayFromAsyncIterableOnRejectedSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::promise_capability_default_resolve_shared_fun(heap).base.base)
    {
        root_name = c"PromiseCapabilityDefaultResolveSharedFun".as_ptr();
        root_index = root_index::kPromiseCapabilityDefaultResolveSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::promise_capability_default_reject_shared_fun(heap).base.base)
    {
        root_name = c"PromiseCapabilityDefaultRejectSharedFun".as_ptr();
        root_index = root_index::kPromiseCapabilityDefaultRejectSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::promise_get_capabilities_executor_shared_fun(heap).base.base)
    {
        root_name = c"PromiseGetCapabilitiesExecutorSharedFun".as_ptr();
        root_index = root_index::kPromiseGetCapabilitiesExecutorSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::promise_all_settled_resolve_element_closure_shared_fun(heap).base.base)
    {
        root_name = c"PromiseAllSettledResolveElementClosureSharedFun".as_ptr();
        root_index = root_index::kPromiseAllSettledResolveElementClosureSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::promise_all_settled_reject_element_closure_shared_fun(heap).base.base)
    {
        root_name = c"PromiseAllSettledRejectElementClosureSharedFun".as_ptr();
        root_index = root_index::kPromiseAllSettledRejectElementClosureSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::promise_all_resolve_element_closure_shared_fun(heap).base.base)
    {
        root_name = c"PromiseAllResolveElementClosureSharedFun".as_ptr();
        root_index = root_index::kPromiseAllResolveElementClosureSharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::promise_any_reject_element_closure_shared_fun(heap).base.base)
    {
        root_name = c"PromiseAnyRejectElementClosureSharedFun".as_ptr();
        root_index = root_index::kPromiseAnyRejectElementClosureSharedFun;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::promise_thrower_finally_shared_fun(heap).base.base) {
        root_name = c"PromiseThrowerFinallySharedFun".as_ptr();
        root_index = root_index::kPromiseThrowerFinallySharedFun;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::promise_value_thunk_finally_shared_fun(heap).base.base) {
        root_name = c"PromiseValueThunkFinallySharedFun".as_ptr();
        root_index = root_index::kPromiseValueThunkFinallySharedFun;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::promise_then_finally_shared_fun(heap).base.base) {
        root_name = c"PromiseThenFinallySharedFun".as_ptr();
        root_index = root_index::kPromiseThenFinallySharedFun;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::promise_catch_finally_shared_fun(heap).base.base) {
        root_name = c"PromiseCatchFinallySharedFun".as_ptr();
        root_index = root_index::kPromiseCatchFinallySharedFun;
    }
    if root_name.is_null()
        && object.base.SafeEquals_1(Heap::shadow_realm_import_value_fulfilled_shared_fun(heap).base.base)
    {
        root_name = c"ShadowRealmImportValueFulfilledSharedFun".as_ptr();
        root_index = root_index::kShadowRealmImportValueFulfilledSharedFun;
    }
    if root_name.is_null()
        && object
            .base
            .SafeEquals_1(Heap::async_iterator_prototype_async_dispose_resolve_closure_shared_fun(heap).base.base)
    {
        root_name = c"AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun".as_ptr();
        root_index = root_index::kAsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::empty_trusted_byte_array(heap).base.base) {
        root_name = c"EmptyTrustedByteArray".as_ptr();
        root_index = root_index::kEmptyTrustedByteArray;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::empty_trusted_fixed_array(heap).base.base) {
        root_name = c"EmptyTrustedFixedArray".as_ptr();
        root_index = root_index::kEmptyTrustedFixedArray;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::empty_trusted_weak_fixed_array(heap).base.base) {
        root_name = c"EmptyTrustedWeakFixedArray".as_ptr();
        root_index = root_index::kEmptyTrustedWeakFixedArray;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::empty_protected_fixed_array(heap).base.base) {
        root_name = c"EmptyProtectedFixedArray".as_ptr();
        root_index = root_index::kEmptyProtectedFixedArray;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::empty_protected_weak_fixed_array(heap).base.base) {
        root_name = c"EmptyProtectedWeakFixedArray".as_ptr();
        root_index = root_index::kEmptyProtectedWeakFixedArray;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::empty_wasm_dispatch_table(heap).base.base) {
        root_name = c"EmptyWasmDispatchTable".as_ptr();
        root_index = root_index::kEmptyWasmDispatchTable;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::smi_string_cache(heap).base.base) {
        root_name = c"SmiStringCache".as_ptr();
        root_index = root_index::kSmiStringCache;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::double_string_cache(heap).base.base) {
        root_name = c"DoubleStringCache".as_ptr();
        root_index = root_index::kDoubleStringCache;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::regexp_split_cache(heap).base.base) {
        root_name = c"RegExpSplitCache".as_ptr();
        root_index = root_index::kRegExpSplitCache;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::cached_bigint_divisor(heap).base) {
        root_name = c"CachedBigIntDivisor".as_ptr();
        root_index = root_index::kCachedBigIntDivisor;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::next_cached_bigint_divisor(heap).base) {
        root_name = c"NextCachedBigIntDivisor".as_ptr();
        root_index = root_index::kNextCachedBigIntDivisor;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::public_symbol_table(heap).base.base) {
        root_name = c"PublicSymbolTable".as_ptr();
        root_index = root_index::kPublicSymbolTable;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::api_symbol_table(heap).base.base) {
        root_name = c"ApiSymbolTable".as_ptr();
        root_index = root_index::kApiSymbolTable;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::api_private_symbol_table(heap).base.base) {
        root_name = c"ApiPrivateSymbolTable".as_ptr();
        root_index = root_index::kApiPrivateSymbolTable;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::script_list(heap).base.base) {
        root_name = c"ScriptList".as_ptr();
        root_index = root_index::kScriptList;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::materialized_objects(heap).base.base) {
        root_name = c"MaterializedObjects".as_ptr();
        root_index = root_index::kMaterializedObjects;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::detached_contexts(heap).base.base) {
        root_name = c"DetachedContexts".as_ptr();
        root_index = root_index::kDetachedContexts;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::feedback_vectors_for_profiling_tools(heap).base) {
        root_name = c"FeedbackVectorsForProfilingTools".as_ptr();
        root_index = root_index::kFeedbackVectorsForProfilingTools;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::serialized_objects(heap).base) {
        root_name = c"SerializedObjects".as_ptr();
        root_index = root_index::kSerializedObjects;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::serialized_global_proxy_sizes(heap).base.base) {
        root_name = c"SerializedGlobalProxySizes".as_ptr();
        root_index = root_index::kSerializedGlobalProxySizes;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::message_listeners(heap).base.base) {
        root_name = c"MessageListeners".as_ptr();
        root_index = root_index::kMessageListeners;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::current_microtask(heap).base) {
        root_name = c"CurrentMicrotask".as_ptr();
        root_index = root_index::kCurrentMicrotask;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::weak_refs_keep_during_job(heap).base) {
        root_name = c"WeakRefsKeepDuringJob".as_ptr();
        root_index = root_index::kWeakRefsKeepDuringJob;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::functions_marked_for_manual_optimization(heap).base) {
        root_name = c"FunctionsMarkedForManualOptimization".as_ptr();
        root_index = root_index::kFunctionsMarkedForManualOptimization;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::functions_marked_for_disabled_eager_inlining(heap).base) {
        root_name = c"FunctionsMarkedForDisabledEagerInlining".as_ptr();
        root_index = root_index::kFunctionsMarkedForDisabledEagerInlining;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::basic_block_profiling_data(heap).base.base) {
        root_name = c"BasicBlockProfilingData".as_ptr();
        root_index = root_index::kBasicBlockProfilingData;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::shared_wasm_memories(heap).base.base) {
        root_name = c"SharedWasmMemories".as_ptr();
        root_index = root_index::kSharedWasmMemories;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::locals_block_list_cache(heap).base) {
        root_name = c"DebugLocalsBlockListCache".as_ptr();
        root_index = root_index::kDebugLocalsBlockListCache;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::js_to_wasm_wrappers(heap).base.base) {
        root_name = c"JSToWasmWrappers".as_ptr();
        root_index = root_index::kJSToWasmWrappers;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::wasm_canonical_rtts(heap).base.base) {
        root_name = c"WasmCanonicalRtts".as_ptr();
        root_index = root_index::kWasmCanonicalRtts;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::wasm_shared_canonical_rtts(heap).base.base) {
        root_name = c"WasmSharedCanonicalRtts".as_ptr();
        root_index = root_index::kWasmSharedCanonicalRtts;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::error_stack_getter_fun_template(heap).base.base) {
        root_name = c"ErrorStackGetterSharedFun".as_ptr();
        root_index = root_index::kErrorStackGetterSharedFun;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::error_stack_setter_fun_template(heap).base.base) {
        root_name = c"ErrorStackSetterSharedFun".as_ptr();
        root_index = root_index::kErrorStackSetterSharedFun;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::last_script_id(heap).base) {
        root_name = c"LastScriptId".as_ptr();
        root_index = root_index::kLastScriptId;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::last_debugging_id(heap).base) {
        root_name = c"LastDebuggingId".as_ptr();
        root_index = root_index::kLastDebuggingId;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::last_stack_trace_id(heap).base) {
        root_name = c"LastStackTraceId".as_ptr();
        root_index = root_index::kLastStackTraceId;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::next_template_serial_number(heap).base) {
        root_name = c"NextTemplateSerialNumber".as_ptr();
        root_index = root_index::kNextTemplateSerialNumber;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::construct_stub_create_deopt_pc_offset(heap).base) {
        root_name = c"ConstructStubCreateDeoptPCOffset".as_ptr();
        root_index = root_index::kConstructStubCreateDeoptPCOffset;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::construct_stub_invoke_deopt_pc_offset(heap).base) {
        root_name = c"ConstructStubInvokeDeoptPCOffset".as_ptr();
        root_index = root_index::kConstructStubInvokeDeoptPCOffset;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::deopt_pc_offset_after_adapt_shadow_stack(heap).base) {
        root_name = c"DeoptPCOffsetAfterAdaptShadowStack".as_ptr();
        root_index = root_index::kDeoptPCOffsetAfterAdaptShadowStack;
    }
    if root_name.is_null() && object.base.SafeEquals_1(Heap::interpreter_entry_return_pc_offset(heap).base) {
        root_name = c"InterpreterEntryReturnPCOffset".as_ptr();
        root_index = root_index::kInterpreterEntryReturnPCOffset;
    }
    if root_name.is_null() {
        return;
    }
    if !RootsTable::IsImmortalImmovable(root_index) {
        return;
    }
    PrintF__IO_FILE_ptr(out, c"  (\"%s\", 0x%05lx): \"%s\",\n".as_ptr(), rt::va!(space_name, root_ptr, root_name));
}

pub unsafe fn DumpSpaceFirstPageAddress(out: *mut _IO_FILE, space: *mut BaseSpace, first_page: usize) {
    let name = ToString_AllocationSpace(BaseSpace::identity(space));
    let compressed = V8HeapCompressionScheme::CompressObject(first_page);
    let unsigned_compressed = compressed as usize;
    PrintF__IO_FILE_ptr(out, c"  0x%08lx: \"%s\",\n".as_ptr(), rt::va!(unsigned_compressed, name));
}

pub unsafe fn DumpSpaceFirstPageAddress_PagedSpace(out: *mut _IO_FILE, space: *mut PagedSpace) {
    let first_page = Space::FirstPageAddress(space as *const Space);
    DumpSpaceFirstPageAddress(out, space as *mut BaseSpace, first_page);
}

pub unsafe fn DumpSpaceFirstPageAddress_ReadOnlySpace(out: *mut _IO_FILE, space: *mut ReadOnlySpace) {
    let first_page = ReadOnlySpace::FirstPageAddress(space);
    DumpSpaceFirstPageAddress(out, space as *mut BaseSpace, first_page);
}

pub unsafe fn DumpHeapConstants(out: *mut _IO_FILE, argv0: *const i8) -> i32 {
    // Start up V8.
    let mut platform = NewDefaultPlatform(
        0,
        idle_task_support::kDisabled,
        in_process_stack_dumping::kDisabled,
        __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
        priority_mode::kDontApply,
    );
    let _platform = rt::guard(&raw mut platform);
    V8::InitializePlatform(platform.get());
    V8::Initialize();
    V8::InitializeExternalStartupData(argv0);
    rt::large!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    let mut mock_arraybuffer_allocator = MockArrayBufferAllocator::new();
    (*create_params).array_buffer_allocator = &raw mut mock_arraybuffer_allocator as *mut ArrayBuffer_Allocator;
    let isolate = Isolate::New(create_params);
    {
        let _scope = rt::scoped(Isolate_Scope::new(isolate));
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        let heap = crate::src::execution::isolate::Isolate::heap(i_isolate);
        let mut safepoint_scope = rt::room!(SafepointScope);
        SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
            &raw mut safepoint_scope,
            i_isolate,
            kGlobalSafepointForSharedSpaceIsolate,
        );
        let _safepoint_scope = rt::guard(&raw mut safepoint_scope);
        let read_only_heap = crate::src::execution::isolate::Isolate::read_only_heap(
            isolate as *const crate::src::execution::isolate::Isolate,
        );
        PrintF__IO_FILE_ptr(out, c"%s".as_ptr(), rt::va!(*kHeader.p()));
        PrintF__IO_FILE_ptr(out, c"INSTANCE_TYPES = {\n".as_ptr(), rt::va!());
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(INTERNALIZED_TWO_BYTE_STRING_TYPE as i32, c"INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(
                EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
                c"EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr()
            ),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(INTERNALIZED_ONE_BYTE_STRING_TYPE as i32, c"INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(
                EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
                c"EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr()
            ),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(
                UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
                c"UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr()
            ),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(
                UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
                c"UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr()
            ),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SEQ_TWO_BYTE_STRING_TYPE as i32, c"SEQ_TWO_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(CONS_TWO_BYTE_STRING_TYPE as i32, c"CONS_TWO_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(EXTERNAL_TWO_BYTE_STRING_TYPE as i32, c"EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SLICED_TWO_BYTE_STRING_TYPE as i32, c"SLICED_TWO_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(THIN_TWO_BYTE_STRING_TYPE as i32, c"THIN_TWO_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SEQ_ONE_BYTE_STRING_TYPE as i32, c"SEQ_ONE_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(CONS_ONE_BYTE_STRING_TYPE as i32, c"CONS_ONE_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(EXTERNAL_ONE_BYTE_STRING_TYPE as i32, c"EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SLICED_ONE_BYTE_STRING_TYPE as i32, c"SLICED_ONE_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(THIN_ONE_BYTE_STRING_TYPE as i32, c"THIN_ONE_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32, c"UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32, c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SHARED_SEQ_TWO_BYTE_STRING_TYPE as i32, c"SHARED_SEQ_TWO_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32, c"SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SHARED_SEQ_ONE_BYTE_STRING_TYPE as i32, c"SHARED_SEQ_ONE_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32, c"SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(
                SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
                c"SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr()
            ),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(
                SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
                c"SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr()
            ),
        );
        PrintF__IO_FILE_ptr(out, c"  %d: \"%s\",\n".as_ptr(), rt::va!(SYMBOL_TYPE as i32, c"SYMBOL_TYPE".as_ptr()));
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(BIG_INT_BASE_TYPE as i32, c"BIG_INT_BASE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(HEAP_NUMBER_TYPE as i32, c"HEAP_NUMBER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(out, c"  %d: \"%s\",\n".as_ptr(), rt::va!(ODDBALL_TYPE as i32, c"ODDBALL_TYPE".as_ptr()));
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32, c"PROMISE_FULFILL_REACTION_JOB_TASK_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32, c"PROMISE_REJECT_REACTION_JOB_TASK_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(ASYNC_RESUME_TASK_TYPE as i32, c"ASYNC_RESUME_TASK_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(CALLABLE_TASK_TYPE as i32, c"CALLABLE_TASK_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(CALLBACK_TASK_TYPE as i32, c"CALLBACK_TASK_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32, c"PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(LOAD_HANDLER_TYPE as i32, c"LOAD_HANDLER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(STORE_HANDLER_TYPE as i32, c"STORE_HANDLER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(ACCESS_CHECK_INFO_TYPE as i32, c"ACCESS_CHECK_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(ACCESSOR_PAIR_TYPE as i32, c"ACCESSOR_PAIR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(ALIASED_ARGUMENTS_ENTRY_TYPE as i32, c"ALIASED_ARGUMENTS_ENTRY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32, c"ARRAY_BOILERPLATE_DESCRIPTION_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(ASYNC_GENERATOR_REQUEST_TYPE as i32, c"ASYNC_GENERATOR_REQUEST_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(BREAK_POINT_TYPE as i32, c"BREAK_POINT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(BREAK_POINT_INFO_TYPE as i32, c"BREAK_POINT_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(BYTECODE_WRAPPER_TYPE as i32, c"BYTECODE_WRAPPER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(CALL_SITE_INFO_TYPE as i32, c"CALL_SITE_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(CLASS_BOILERPLATE_TYPE as i32, c"CLASS_BOILERPLATE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(CLASS_POSITIONS_TYPE as i32, c"CLASS_POSITIONS_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(CODE_WRAPPER_TYPE as i32, c"CODE_WRAPPER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32, c"DEBUG_SCRIPT_SCOPE_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(ENUM_CACHE_TYPE as i32, c"ENUM_CACHE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(ERROR_STACK_DATA_TYPE as i32, c"ERROR_STACK_DATA_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(FEEDBACK_CELL_TYPE as i32, c"FEEDBACK_CELL_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(FOR_IN_ENUMERATOR_HOLDER_TYPE as i32, c"FOR_IN_ENUMERATOR_HOLDER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32, c"FUNCTION_TEMPLATE_RARE_DATA_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(MODULE_REQUEST_TYPE as i32, c"MODULE_REQUEST_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(PROMISE_CAPABILITY_TYPE as i32, c"PROMISE_CAPABILITY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(PROMISE_REACTION_TYPE as i32, c"PROMISE_REACTION_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32, c"PROPERTY_DESCRIPTOR_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(PROTOTYPE_INFO_TYPE as i32, c"PROTOTYPE_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32, c"PROTOTYPE_SHARED_CLOSURE_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32, c"REG_EXP_BOILERPLATE_DESCRIPTION_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(REG_EXP_DATA_WRAPPER_TYPE as i32, c"REG_EXP_DATA_WRAPPER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(out, c"  %d: \"%s\",\n".as_ptr(), rt::va!(SCRIPT_TYPE as i32, c"SCRIPT_TYPE".as_ptr()));
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SCRIPT_OR_MODULE_TYPE as i32, c"SCRIPT_OR_MODULE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32, c"SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(STACK_FRAME_INFO_TYPE as i32, c"STACK_FRAME_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(STACK_TRACE_INFO_TYPE as i32, c"STACK_TRACE_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32, c"TEMPLATE_OBJECT_DESCRIPTION_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(out, c"  %d: \"%s\",\n".as_ptr(), rt::va!(TUPLE2_TYPE as i32, c"TUPLE2_TYPE".as_ptr()));
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_EXCEPTION_TAG_TYPE as i32, c"WASM_EXCEPTION_TAG_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(
                UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32,
                c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE".as_ptr()
            ),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(
                UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32,
                c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE".as_ptr()
            ),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(
                UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32,
                c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE".as_ptr()
            ),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(
                UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32,
                c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE".as_ptr()
            ),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(REG_EXP_DATA_TYPE as i32, c"REG_EXP_DATA_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(ATOM_REG_EXP_DATA_TYPE as i32, c"ATOM_REG_EXP_DATA_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(IR_REG_EXP_DATA_TYPE as i32, c"IR_REG_EXP_DATA_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_FUNCTION_DATA_TYPE as i32, c"WASM_FUNCTION_DATA_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_CAPI_FUNCTION_DATA_TYPE as i32, c"WASM_CAPI_FUNCTION_DATA_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_EXPORTED_FUNCTION_DATA_TYPE as i32, c"WASM_EXPORTED_FUNCTION_DATA_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(BYTECODE_ARRAY_TYPE as i32, c"BYTECODE_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(out, c"  %d: \"%s\",\n".as_ptr(), rt::va!(CODE_TYPE as i32, c"CODE_TYPE".as_ptr()));
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(DEBUG_INFO_TYPE as i32, c"DEBUG_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(INTERPRETER_DATA_TYPE as i32, c"INTERPRETER_DATA_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_DISPATCH_TABLE_TYPE as i32, c"WASM_DISPATCH_TABLE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_INTERNAL_FUNCTION_TYPE as i32, c"WASM_INTERNAL_FUNCTION_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_SUSPENDER_OBJECT_TYPE as i32, c"WASM_SUSPENDER_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_TRUSTED_INSTANCE_DATA_TYPE as i32, c"WASM_TRUSTED_INSTANCE_DATA_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(PROTECTED_FIXED_ARRAY_TYPE as i32, c"PROTECTED_FIXED_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32, c"PROTECTED_WEAK_FIXED_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(TRUSTED_BYTE_ARRAY_TYPE as i32, c"TRUSTED_BYTE_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(TRUSTED_FIXED_ARRAY_TYPE as i32, c"TRUSTED_FIXED_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32, c"TRUSTED_WEAK_FIXED_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(INSTRUCTION_STREAM_TYPE as i32, c"INSTRUCTION_STREAM_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32, c"SHARED_FUNCTION_INFO_WRAPPER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(TRUSTED_FOREIGN_TYPE as i32, c"TRUSTED_FOREIGN_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32, c"WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_IMPORT_DATA_TYPE as i32, c"WASM_IMPORT_DATA_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(out, c"  %d: \"%s\",\n".as_ptr(), rt::va!(MAP_TYPE as i32, c"MAP_TYPE".as_ptr()));
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_CUSTOM_MAP_TYPE as i32, c"WASM_CUSTOM_MAP_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(out, c"  %d: \"%s\",\n".as_ptr(), rt::va!(FOREIGN_TYPE as i32, c"FOREIGN_TYPE".as_ptr()));
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(FIXED_ARRAY_TYPE as i32, c"FIXED_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(HASH_TABLE_TYPE as i32, c"HASH_TABLE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(EPHEMERON_HASH_TABLE_TYPE as i32, c"EPHEMERON_HASH_TABLE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(GLOBAL_DICTIONARY_TYPE as i32, c"GLOBAL_DICTIONARY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(NAME_DICTIONARY_TYPE as i32, c"NAME_DICTIONARY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(NAME_TO_INDEX_HASH_TABLE_TYPE as i32, c"NAME_TO_INDEX_HASH_TABLE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(NUMBER_DICTIONARY_TYPE as i32, c"NUMBER_DICTIONARY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(REGISTERED_SYMBOL_TABLE_TYPE as i32, c"REGISTERED_SYMBOL_TABLE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SIMPLE_NAME_DICTIONARY_TYPE as i32, c"SIMPLE_NAME_DICTIONARY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SIMPLE_NUMBER_DICTIONARY_TYPE as i32, c"SIMPLE_NUMBER_DICTIONARY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(ORDERED_HASH_MAP_TYPE as i32, c"ORDERED_HASH_MAP_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(ORDERED_HASH_SET_TYPE as i32, c"ORDERED_HASH_SET_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(ORDERED_NAME_DICTIONARY_TYPE as i32, c"ORDERED_NAME_DICTIONARY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WEAK_FIXED_ARRAY_TYPE as i32, c"WEAK_FIXED_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(TRANSITION_ARRAY_TYPE as i32, c"TRANSITION_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(BYTE_ARRAY_TYPE as i32, c"BYTE_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32, c"CLOSURE_FEEDBACK_CELL_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(FIXED_DOUBLE_ARRAY_TYPE as i32, c"FIXED_DOUBLE_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32, c"OBJECT_BOILERPLATE_DESCRIPTION_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(REG_EXP_MATCH_INFO_TYPE as i32, c"REG_EXP_MATCH_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32, c"SLOPPY_ARGUMENTS_ELEMENTS_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32, c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(AWAIT_CONTEXT_TYPE as i32, c"AWAIT_CONTEXT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(BLOCK_CONTEXT_TYPE as i32, c"BLOCK_CONTEXT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(CATCH_CONTEXT_TYPE as i32, c"CATCH_CONTEXT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(DEBUG_EVALUATE_CONTEXT_TYPE as i32, c"DEBUG_EVALUATE_CONTEXT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(EVAL_CONTEXT_TYPE as i32, c"EVAL_CONTEXT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(FUNCTION_CONTEXT_TYPE as i32, c"FUNCTION_CONTEXT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(MODULE_CONTEXT_TYPE as i32, c"MODULE_CONTEXT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(NATIVE_CONTEXT_TYPE as i32, c"NATIVE_CONTEXT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SCRIPT_CONTEXT_TYPE as i32, c"SCRIPT_CONTEXT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WITH_CONTEXT_TYPE as i32, c"WITH_CONTEXT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32, c"TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32, c"TURBOSHAFT_FLOAT64_SET_TYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32, c"TURBOSHAFT_WORD32_RANGE_TYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32, c"TURBOSHAFT_WORD32_SET_TYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32, c"TURBOSHAFT_WORD64_RANGE_TYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32, c"TURBOSHAFT_WORD64_SET_TYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(TURBOFAN_BITSET_TYPE_TYPE as i32, c"TURBOFAN_BITSET_TYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32, c"TURBOFAN_HEAP_CONSTANT_TYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(
                TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32,
                c"TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE".as_ptr()
            ),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(TURBOFAN_RANGE_TYPE_TYPE as i32, c"TURBOFAN_RANGE_TYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(TURBOFAN_UNION_TYPE_TYPE as i32, c"TURBOFAN_UNION_TYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SMALL_ORDERED_HASH_MAP_TYPE as i32, c"SMALL_ORDERED_HASH_MAP_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SMALL_ORDERED_HASH_SET_TYPE as i32, c"SMALL_ORDERED_HASH_SET_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32, c"SMALL_ORDERED_NAME_DICTIONARY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(FUNCTION_TEMPLATE_INFO_TYPE as i32, c"FUNCTION_TEMPLATE_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(OBJECT_TEMPLATE_INFO_TYPE as i32, c"OBJECT_TEMPLATE_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(DICTIONARY_TEMPLATE_INFO_TYPE as i32, c"DICTIONARY_TEMPLATE_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SOURCE_TEXT_MODULE_TYPE as i32, c"SOURCE_TEXT_MODULE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SYNTHETIC_MODULE_TYPE as i32, c"SYNTHETIC_MODULE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(ACCESSOR_INFO_TYPE as i32, c"ACCESSOR_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(ALLOCATION_SITE_TYPE as i32, c"ALLOCATION_SITE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(ARRAY_LIST_TYPE as i32, c"ARRAY_LIST_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(out, c"  %d: \"%s\",\n".as_ptr(), rt::va!(CELL_TYPE as i32, c"CELL_TYPE".as_ptr()));
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(CONTEXT_CELL_TYPE as i32, c"CONTEXT_CELL_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(COVERAGE_INFO_TYPE as i32, c"COVERAGE_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(CPP_GCMANAGED_BASE_TYPE as i32, c"CPP_GCMANAGED_BASE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32, c"CPP_HEAP_EXTERNAL_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(DESCRIPTOR_ARRAY_TYPE as i32, c"DESCRIPTOR_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(DOUBLE_STRING_CACHE_TYPE as i32, c"DOUBLE_STRING_CACHE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(EMBEDDER_DATA_ARRAY_TYPE as i32, c"EMBEDDER_DATA_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(FEEDBACK_METADATA_TYPE as i32, c"FEEDBACK_METADATA_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(FEEDBACK_VECTOR_TYPE as i32, c"FEEDBACK_VECTOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(out, c"  %d: \"%s\",\n".as_ptr(), rt::va!(FILLER_TYPE as i32, c"FILLER_TYPE".as_ptr()));
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(FREE_SPACE_TYPE as i32, c"FREE_SPACE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(HASH_SEED_WRAPPER_TYPE as i32, c"HASH_SEED_WRAPPER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(out, c"  %d: \"%s\",\n".as_ptr(), rt::va!(HOLE_TYPE as i32, c"HOLE_TYPE".as_ptr()));
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(INTERCEPTOR_INFO_TYPE as i32, c"INTERCEPTOR_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(MEGA_DOM_HANDLER_TYPE as i32, c"MEGA_DOM_HANDLER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32, c"ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(PREPARSE_DATA_TYPE as i32, c"PREPARSE_DATA_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(PROPERTY_ARRAY_TYPE as i32, c"PROPERTY_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(PROPERTY_CELL_TYPE as i32, c"PROPERTY_CELL_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SCOPE_INFO_TYPE as i32, c"SCOPE_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SCRIPT_CONTEXT_TABLE_TYPE as i32, c"SCRIPT_CONTEXT_TABLE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SHARED_FUNCTION_INFO_TYPE as i32, c"SHARED_FUNCTION_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SORT_STATE_TYPE as i32, c"SORT_STATE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(SWISS_NAME_DICTIONARY_TYPE as i32, c"SWISS_NAME_DICTIONARY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(UNINITIALIZED_HEAP_NUMBER_TYPE as i32, c"UNINITIALIZED_HEAP_NUMBER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_CONTINUATION_OBJECT_TYPE as i32, c"WASM_CONTINUATION_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_FAST_API_CALL_DATA_TYPE as i32, c"WASM_FAST_API_CALL_DATA_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_FUNC_REF_TYPE as i32, c"WASM_FUNC_REF_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_NULL_TYPE as i32, c"WASM_NULL_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_RESUME_DATA_TYPE as i32, c"WASM_RESUME_DATA_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_STACK_OBJECT_TYPE as i32, c"WASM_STACK_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_STRING_VIEW_ITER_TYPE as i32, c"WASM_STRING_VIEW_ITER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_TYPE_INFO_TYPE as i32, c"WASM_TYPE_INFO_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WEAK_ARRAY_LIST_TYPE as i32, c"WEAK_ARRAY_LIST_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WEAK_CELL_TYPE as i32, c"WEAK_CELL_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_ARRAY_TYPE as i32, c"WASM_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_STRUCT_TYPE as i32, c"WASM_STRUCT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(out, c"  %d: \"%s\",\n".as_ptr(), rt::va!(JS_PROXY_TYPE as i32, c"JS_PROXY_TYPE".as_ptr()));
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_OBJECT_TYPE as i32, c"JS_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_MODULE_NAMESPACE_TYPE as i32, c"JS_MODULE_NAMESPACE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32, c"JS_DEFERRED_MODULE_NAMESPACE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_GLOBAL_OBJECT_TYPE as i32, c"JS_GLOBAL_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_GLOBAL_PROXY_TYPE as i32, c"JS_GLOBAL_PROXY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_SPECIAL_API_OBJECT_TYPE as i32, c"JS_SPECIAL_API_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_PRIMITIVE_WRAPPER_TYPE as i32, c"JS_PRIMITIVE_WRAPPER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_API_OBJECT_TYPE as i32, c"JS_API_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_LAST_DUMMY_API_OBJECT_TYPE as i32, c"JS_LAST_DUMMY_API_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_DATA_VIEW_TYPE as i32, c"JS_DATA_VIEW_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_RAB_GSAB_DATA_VIEW_TYPE as i32, c"JS_RAB_GSAB_DATA_VIEW_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_TYPED_ARRAY_TYPE as i32, c"JS_TYPED_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_DETACHED_TYPED_ARRAY_TYPE as i32, c"JS_DETACHED_TYPED_ARRAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ARRAY_BUFFER_TYPE as i32, c"JS_ARRAY_BUFFER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32, c"JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32, c"JS_FUNCTION_WITH_PROTOTYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32, c"BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32, c"BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32, c"FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32, c"FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32, c"FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32, c"INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32, c"INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32, c"INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32, c"UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32, c"UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(
                UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
                c"UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr()
            ),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32, c"UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ARRAY_CONSTRUCTOR_TYPE as i32, c"JS_ARRAY_CONSTRUCTOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_PROMISE_CONSTRUCTOR_TYPE as i32, c"JS_PROMISE_CONSTRUCTOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_REG_EXP_CONSTRUCTOR_TYPE as i32, c"JS_REG_EXP_CONSTRUCTOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_CLASS_CONSTRUCTOR_TYPE as i32, c"JS_CLASS_CONSTRUCTOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_BOUND_FUNCTION_TYPE as i32, c"JS_BOUND_FUNCTION_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_WRAPPED_FUNCTION_TYPE as i32, c"JS_WRAPPED_FUNCTION_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32, c"JS_ARRAY_ITERATOR_PROTOTYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ITERATOR_PROTOTYPE_TYPE as i32, c"JS_ITERATOR_PROTOTYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32, c"JS_MAP_ITERATOR_PROTOTYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_OBJECT_PROTOTYPE_TYPE as i32, c"JS_OBJECT_PROTOTYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_PROMISE_PROTOTYPE_TYPE as i32, c"JS_PROMISE_PROTOTYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_REG_EXP_PROTOTYPE_TYPE as i32, c"JS_REG_EXP_PROTOTYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_SET_ITERATOR_PROTOTYPE_TYPE as i32, c"JS_SET_ITERATOR_PROTOTYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_SET_PROTOTYPE_TYPE as i32, c"JS_SET_PROTOTYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32, c"JS_STRING_ITERATOR_PROTOTYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32, c"JS_TYPED_ARRAY_PROTOTYPE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ITERATOR_CONCAT_HELPER_TYPE as i32, c"JS_ITERATOR_CONCAT_HELPER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ITERATOR_DROP_HELPER_TYPE as i32, c"JS_ITERATOR_DROP_HELPER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ITERATOR_FILTER_HELPER_TYPE as i32, c"JS_ITERATOR_FILTER_HELPER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32, c"JS_ITERATOR_FLAT_MAP_HELPER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ITERATOR_MAP_HELPER_TYPE as i32, c"JS_ITERATOR_MAP_HELPER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ITERATOR_TAKE_HELPER_TYPE as i32, c"JS_ITERATOR_TAKE_HELPER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ITERATOR_ZIP_HELPER_TYPE as i32, c"JS_ITERATOR_ZIP_HELPER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32, c"JS_ITERATOR_ZIP_KEYED_HELPER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_MAP_KEY_ITERATOR_TYPE as i32, c"JS_MAP_KEY_ITERATOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32, c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_MAP_VALUE_ITERATOR_TYPE as i32, c"JS_MAP_VALUE_ITERATOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_SET_KEY_VALUE_ITERATOR_TYPE as i32, c"JS_SET_KEY_VALUE_ITERATOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_SET_VALUE_ITERATOR_TYPE as i32, c"JS_SET_VALUE_ITERATOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_DISPOSABLE_STACK_BASE_TYPE as i32, c"JS_DISPOSABLE_STACK_BASE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ASYNC_DISPOSABLE_STACK_TYPE as i32, c"JS_ASYNC_DISPOSABLE_STACK_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_SYNC_DISPOSABLE_STACK_TYPE as i32, c"JS_SYNC_DISPOSABLE_STACK_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_GENERATOR_OBJECT_TYPE as i32, c"JS_GENERATOR_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ASYNC_FUNCTION_OBJECT_TYPE as i32, c"JS_ASYNC_FUNCTION_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ASYNC_GENERATOR_OBJECT_TYPE as i32, c"JS_ASYNC_GENERATOR_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(out, c"  %d: \"%s\",\n".as_ptr(), rt::va!(JS_MAP_TYPE as i32, c"JS_MAP_TYPE".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  %d: \"%s\",\n".as_ptr(), rt::va!(JS_SET_TYPE as i32, c"JS_SET_TYPE".as_ptr()));
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32, c"JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_PROMISE_TYPE as i32, c"JS_PROMISE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_WEAK_MAP_TYPE as i32, c"JS_WEAK_MAP_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_WEAK_SET_TYPE as i32, c"JS_WEAK_SET_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ARGUMENTS_OBJECT_TYPE as i32, c"JS_ARGUMENTS_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(out, c"  %d: \"%s\",\n".as_ptr(), rt::va!(JS_ARRAY_TYPE as i32, c"JS_ARRAY_TYPE".as_ptr()));
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ARRAY_ITERATOR_TYPE as i32, c"JS_ARRAY_ITERATOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32, c"JS_ASYNC_FROM_SYNC_ITERATOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_COLLATOR_TYPE as i32, c"JS_COLLATOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32, c"JS_CONTEXT_EXTENSION_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(out, c"  %d: \"%s\",\n".as_ptr(), rt::va!(JS_DATE_TYPE as i32, c"JS_DATE_TYPE".as_ptr()));
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_DATE_TIME_FORMAT_TYPE as i32, c"JS_DATE_TIME_FORMAT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_DISPLAY_NAMES_TYPE as i32, c"JS_DISPLAY_NAMES_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_DURATION_FORMAT_TYPE as i32, c"JS_DURATION_FORMAT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(out, c"  %d: \"%s\",\n".as_ptr(), rt::va!(JS_ERROR_TYPE as i32, c"JS_ERROR_TYPE".as_ptr()));
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_EXTERNAL_OBJECT_TYPE as i32, c"JS_EXTERNAL_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_FINALIZATION_REGISTRY_TYPE as i32, c"JS_FINALIZATION_REGISTRY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_LIST_FORMAT_TYPE as i32, c"JS_LIST_FORMAT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_LOCALE_TYPE as i32, c"JS_LOCALE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_MESSAGE_OBJECT_TYPE as i32, c"JS_MESSAGE_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_NUMBER_FORMAT_TYPE as i32, c"JS_NUMBER_FORMAT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_PLURAL_RULES_TYPE as i32, c"JS_PLURAL_RULES_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_RAW_JSON_TYPE as i32, c"JS_RAW_JSON_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_REG_EXP_TYPE as i32, c"JS_REG_EXP_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_REG_EXP_STRING_ITERATOR_TYPE as i32, c"JS_REG_EXP_STRING_ITERATOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_RELATIVE_TIME_FORMAT_TYPE as i32, c"JS_RELATIVE_TIME_FORMAT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_SEGMENT_ITERATOR_TYPE as i32, c"JS_SEGMENT_ITERATOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_SEGMENTER_TYPE as i32, c"JS_SEGMENTER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_SEGMENTS_TYPE as i32, c"JS_SEGMENTS_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_SHADOW_REALM_TYPE as i32, c"JS_SHADOW_REALM_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_STRING_ITERATOR_TYPE as i32, c"JS_STRING_ITERATOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_TEMPORAL_DURATION_TYPE as i32, c"JS_TEMPORAL_DURATION_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_TEMPORAL_INSTANT_TYPE as i32, c"JS_TEMPORAL_INSTANT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_TEMPORAL_PLAIN_DATE_TYPE as i32, c"JS_TEMPORAL_PLAIN_DATE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32, c"JS_TEMPORAL_PLAIN_DATE_TIME_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32, c"JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_TEMPORAL_PLAIN_TIME_TYPE as i32, c"JS_TEMPORAL_PLAIN_TIME_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32, c"JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32, c"JS_TEMPORAL_ZONED_DATE_TIME_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_V8_BREAK_ITERATOR_TYPE as i32, c"JS_V8_BREAK_ITERATOR_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_VALID_ITERATOR_WRAPPER_TYPE as i32, c"JS_VALID_ITERATOR_WRAPPER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(JS_WEAK_REF_TYPE as i32, c"JS_WEAK_REF_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_CUSTOM_MAP_WRAPPER_TYPE as i32, c"WASM_CUSTOM_MAP_WRAPPER_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_EXCEPTION_PACKAGE_TYPE as i32, c"WASM_EXCEPTION_PACKAGE_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_GLOBAL_OBJECT_TYPE as i32, c"WASM_GLOBAL_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_INSTANCE_OBJECT_TYPE as i32, c"WASM_INSTANCE_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_MEMORY_OBJECT_TYPE as i32, c"WASM_MEMORY_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_MODULE_OBJECT_TYPE as i32, c"WASM_MODULE_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_SUSPENDING_OBJECT_TYPE as i32, c"WASM_SUSPENDING_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_TABLE_OBJECT_TYPE as i32, c"WASM_TABLE_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_TAG_OBJECT_TYPE as i32, c"WASM_TAG_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(
            out,
            c"  %d: \"%s\",\n".as_ptr(),
            rt::va!(WASM_VALUE_OBJECT_TYPE as i32, c"WASM_VALUE_OBJECT_TYPE".as_ptr()),
        );
        PrintF__IO_FILE_ptr(out, c"}\n".as_ptr(), rt::va!());
        {
            // Dump the KNOWN_MAP table to the console.
            PrintF__IO_FILE_ptr(out, c"\n# List of known V8 maps.\n".as_ptr(), rt::va!());
            PrintF__IO_FILE_ptr(out, c"KNOWN_MAPS = {\n".as_ptr(), rt::va!());
            let mut ro_iterator = rt::room!(ReadOnlyHeapObjectIterator);
            ReadOnlyHeapObjectIterator::ctor(&raw mut ro_iterator, read_only_heap);
            let mut object = ReadOnlyHeapObjectIterator::Next(&raw mut ro_iterator);
            while !object.is_null() {
                'next: {
                    if IsInaccessible(object) {
                        break 'next;
                    }
                    if !IsMap_Tagged_HeapObject(object) {
                        break 'next;
                    }
                    DumpKnownMap(out, heap, ToString_AllocationSpace(RO_SPACE), object);
                }
                object = ReadOnlyHeapObjectIterator::Next(&raw mut ro_iterator);
            }
            let mut iterator = rt::room!(PagedSpaceObjectIterator);
            PagedSpaceObjectIterator::ctor(&raw mut iterator, heap, Heap::old_space(heap) as *const PagedSpaceBase);
            let _iterator = rt::guard(&raw mut iterator);
            let mut object = PagedSpaceObjectIterator::Next(&raw mut iterator);
            while !object.is_null() {
                'next: {
                    if !IsMap_Tagged_HeapObject(object) {
                        break 'next;
                    }
                    DumpKnownMap(
                        out,
                        heap,
                        ToString_AllocationSpace(BaseSpace::identity(Heap::old_space(heap) as *const BaseSpace)),
                        object,
                    );
                }
                object = PagedSpaceObjectIterator::Next(&raw mut iterator);
            }
            PrintF__IO_FILE_ptr(out, c"}\n".as_ptr(), rt::va!());
        }
        {
            // Dump the KNOWN_OBJECTS table to the console.
            PrintF__IO_FILE_ptr(out, c"\n# List of known V8 objects.\n".as_ptr(), rt::va!());
            PrintF__IO_FILE_ptr(out, c"KNOWN_OBJECTS = {\n".as_ptr(), rt::va!());
            let mut ro_iterator = rt::room!(ReadOnlyHeapObjectIterator);
            ReadOnlyHeapObjectIterator::ctor(&raw mut ro_iterator, read_only_heap);
            let mut object = ReadOnlyHeapObjectIterator::Next(&raw mut ro_iterator);
            while !object.is_null() {
                'next: {
                    // Skip read-only heap maps, they will be reported elsewhere.
                    if !IsInaccessible(object) && IsMap_Tagged_HeapObject(object) {
                        break 'next;
                    }
                    DumpKnownObject(out, heap, ToString_AllocationSpace(RO_SPACE), object);
                }
                object = ReadOnlyHeapObjectIterator::Next(&raw mut ro_iterator);
            }
            let mut spit = PagedSpaceIterator::new(heap);
            let mut s = PagedSpaceIterator::Next(&raw mut spit);
            while !s.is_null() {
                'next: {
                    let mut it = rt::room!(PagedSpaceObjectIterator);
                    PagedSpaceObjectIterator::ctor(&raw mut it, heap, s as *const PagedSpaceBase);
                    let _it = rt::guard(&raw mut it);
                    // Code objects are generally platform-dependent.
                    if BaseSpace::identity(s as *const BaseSpace) as i32 == CODE_SPACE as i32 {
                        break 'next;
                    }
                    let sname = ToString_AllocationSpace(BaseSpace::identity(s as *const BaseSpace));
                    let mut o = PagedSpaceObjectIterator::Next(&raw mut it);
                    while !o.is_null() {
                        DumpKnownObject(out, heap, sname, o);
                        o = PagedSpaceObjectIterator::Next(&raw mut it);
                    }
                }
                s = PagedSpaceIterator::Next(&raw mut spit);
            }
            PrintF__IO_FILE_ptr(out, c"}\n".as_ptr(), rt::va!());
        }
        // Dump a list of addresses for the first page of each space that contains
        // objects in the other tables above. This is only useful if two
        // assumptions hold:
        // 1. Those pages are positioned deterministically within the heap
        //    reservation block during snapshot deserialization.
        // 2. Those pages cannot ever be moved (such as by compaction).
        PrintF__IO_FILE_ptr(
            out,
            c"\n# Lower 32 bits of first page addresses for various heap spaces.\n".as_ptr(),
            rt::va!(),
        );
        PrintF__IO_FILE_ptr(out, c"HEAP_FIRST_PAGES = {\n".as_ptr(), rt::va!());
        let mut it = PagedSpaceIterator::new(heap);
        let mut s = PagedSpaceIterator::Next(&raw mut it);
        while !s.is_null() {
            'next: {
                // Code page is different on Windows vs Linux (bug v8:9844), so skip it.
                if BaseSpace::identity(s as *const BaseSpace) as i32 == CODE_SPACE as i32 {
                    break 'next;
                }
                // Trusted space is allocated in a different part of the address space,
                // so skip it as well.
                if BaseSpace::identity(s as *const BaseSpace) as i32 == TRUSTED_SPACE as i32 {
                    break 'next;
                }
                if !PagedSpaceBase::first_page(s as *mut PagedSpaceBase).is_null() {
                    DumpSpaceFirstPageAddress_PagedSpace(out, s);
                }
            }
            s = PagedSpaceIterator::Next(&raw mut it);
        }
        DumpSpaceFirstPageAddress_ReadOnlySpace(out, ReadOnlyHeap::read_only_space(read_only_heap));
        PrintF__IO_FILE_ptr(out, c"}\n".as_ptr(), rt::va!());
        // Dump frame markers
        PrintF__IO_FILE_ptr(out, c"\n# List of known V8 Frame Markers.\n".as_ptr(), rt::va!());
        PrintF__IO_FILE_ptr(out, c"FRAME_MARKERS = (\n".as_ptr(), rt::va!());
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"ENTRY".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"CONSTRUCT_ENTRY".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"EXIT".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"INTERPRETED".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"BASELINE".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"MAGLEV".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"TURBOFAN_JS".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"STUB".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"TURBOFAN_STUB_WITH_CONTEXT".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"BUILTIN_CONTINUATION".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"JAVASCRIPT_BUILTIN_CONTINUATION".as_ptr()));
        PrintF__IO_FILE_ptr(
            out,
            c"  \"%s\",\n".as_ptr(),
            rt::va!(c"JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH".as_ptr()),
        );
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"INTERNAL".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"CONSTRUCT".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"FAST_CONSTRUCT".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"BUILTIN".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"BUILTIN_EXIT".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"API_CALLBACK_EXIT".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"API_CONSTRUCT_EXIT".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"API_NAMED_ACCESSOR_EXIT".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"API_INDEXED_ACCESSOR_EXIT".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"NATIVE".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"IRREGEXP".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"WASM".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"WASM_TO_JS".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"JS_TO_WASM".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"WASM_JSPI".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"WASM_DEBUG_BREAK".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"C_WASM_ENTRY".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"WASM_STACK_ENTRY".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"WASM_STACK_EXIT".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"WASM_EXIT".as_ptr()));
        PrintF__IO_FILE_ptr(out, c"  \"%s\",\n".as_ptr(), rt::va!(c"WASM_LIFTOFF_SETUP".as_ptr()));
        PrintF__IO_FILE_ptr(out, c")\n".as_ptr(), rt::va!());
    }
    PrintF__IO_FILE_ptr(
        out,
        c"\n# This set of constants is generated from a %s build.\n".as_ptr(),
        rt::va!(*kBuild.p()),
    );
    // Teardown.
    Isolate::Dispose(isolate);
    V8::Dispose();
    V8::DisposePlatform();
    0
}

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 {
    let mut out = *stdout.p();
    if argc > 2 && strcmp(*argv.add(1), c"--outfile".as_ptr()) == 0 {
        out = fopen(*argv.add(2), c"wb".as_ptr());
    }
    DumpHeapConstants(out, *argv.add(0))
}
