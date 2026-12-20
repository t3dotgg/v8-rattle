// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/translated-state.cc, src/deoptimizer/translated-state.h

use crate::instance_types;
use crate::include::v8_internal::{CppHeapPointerTagRange, HEAP_OBJECT_TAG, NULL_ADDRESS};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::Destroy;
use crate::lib::array::array;
use crate::lib::deque::deque;
use crate::lib::ios::{dec, hex};
use crate::lib::memory::{UniquePtrArray_2, allocator};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::stack::stack;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::atomicops::relaxed_store_i32;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
use crate::src::base::logging::{
    check, check_3, check_eq, check_eq_2, check_ge, check_gt_4, check_lt_3, check_lt_4, cmp_eq_impl_i32_lhs,
    cmp_eq_impl_ptr_5, fatal, unimplemented, unreachable, v8_fatal,
};
use crate::src::base::memory::{memory, read_unaligned_value_2};
use crate::src::base::numerics::safe_conversions::{checked_cast_u32_i32, checked_cast_u32_usize};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{
    InvalidateExternalPointerSlots, InvalidateRecordedSlots, JSDispatchHandle, SafeHeapObjectSize,
};
use crate::src::codegen::register_base::{RegisterBase, print_register};
use crate::src::codegen::safepoint_table_base::SafepointEntryBase;
use crate::src::codegen::x64::register_x64::{XMMRegister, register_name_xmm_register};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, CreateArgumentsType, HeapObjectReferenceType, RELEASE_STORE,
    SYSTEM_POINTER_SIZE, SpeculationMode, TAGGED_SIZE, print_create_arguments_type,
};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::logging::{
    cmp_eq_impl_handle_state, cmp_eq_impl_js_function, cmp_eq_impl_materialization_state, cmp_eq_impl_object_smi,
    cmp_eq_impl_storage_kind, cmp_eq_impl_translated_frame_kind, cmp_eq_impl_translated_value_kind,
    cmp_eq_impl_translation_opcode, cmp_ne_impl_materialization_state,
};
use crate::src::copies::base::small_vector::{INLINE_SIZE_3, INLINE_SIZE_8};
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, LazyDeoptimizeReason};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::frame_description::RegisterValues;
use crate::src::deoptimizer::materialized_object_store::MaterializedObjectStore;
use crate::src::deoptimizer::translation_opcode::{
    TranslationOpcode, translation_opcode_is_begin, translation_opcode_operand_count,
};
use crate::src::diagnostics::disasm::NameConverter;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::frames::{JavaScriptFrame, OptimizedJSFrame, StackFrame};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::numbers::conversions::double_to_smi_integer;
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{CastTraitsImpl, cast, checked_cast, is, sbx_cast_union};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::deoptimization_data::{
    DeoptTranslationIterator, DeoptimizationData, DeoptimizationFrameTranslationIterator, DeoptimizationLiteral,
    DeoptimizationLiteralArray, DeoptimizationLiteralKind,
};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{
    DEFAULT_MODE, FixedArray, ProtectedFixedArray, TaggedArrayBase, TaggedArrayBaseProtectedFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray, PrimitiveArrayBase};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{
    CastTraitsRegExpDataWrapper, HeapObject, is_fixed_double_array_heap_object, is_heap_number,
    is_heap_number_heap_object, is_map_heap_object,
};
use crate::src::objects::hole::{ArgumentsMarker, Hole, TheHole};
use crate::src::objects::instance_type::{is_js_array_map, is_js_function, is_js_object_map, is_js_regexp};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_regexp::{JSRegExp, RegExpData, RegExpDataWrapper};
use crate::src::objects::map::Map;
use crate::src::objects::object_macros::write_barrier;
use crate::src::objects::object_predicates::{is_heap_object, is_number, is_smi_object};
use crate::src::objects::objects::{Brief, CastTraitsBytecodeArray, Object, WriteBarrierMode, print_brief, short_print};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::{Number, Union};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck_eq;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer_tag::REGEXP_DATA_TRUSTED_POINTER_TAG;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot, print_f_io_file, print_feedback_slot};
use crate::src::wasm::value_type::ValueKind;
use rt::offset_of;

// The Translated{Value,Frame,State} class hierarchy are a set of utility
// functions to work with the combination of translations (built from a
// DeoptimizationFrameTranslation) and the actual current CPU state (represented
// by RegisterValues).
//
// TranslatedState: describes the entire stack state of the current optimized
// frame, contains:
//
// TranslatedFrame: describes a single unoptimized frame, contains:
//
// TranslatedValue: the actual value of some location.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TranslatedValue {
    pub kind: TranslatedValueKind,
    pub materialization_state: MaterializationState,
    /// This is only needed for materialization of
    /// objects and constructing handles (to get
    /// to the isolate).
    pub container: *mut TranslatedState,
    /// Contains the materialized value or the
    /// byte-array that will be later morphed into
    /// the materialized object.
    pub storage: Handle<HeapObject>,
    /// kind is kSimd128.
    pub simd128_value: Simd128,
}

impl TranslatedValue {
    /// kind kTagged. After handlification it is always nullptr.
    #[inline(always)]
    pub unsafe fn raw_literal_value(&self) -> *mut TaggedObject { &raw const self.simd128_value as *mut TaggedObject }

    /// kind is kUInt32 or BoolBit.
    #[inline(always)]
    pub unsafe fn uint32_value_value(&self) -> *mut u32 { &raw const self.simd128_value as *mut u32 }

    /// kind is kInt32.
    #[inline(always)]
    pub unsafe fn int32_value_value(&self) -> *mut i32 { &raw const self.simd128_value as *mut i32 }

    /// kind is Uint64ToBigInt.
    #[inline(always)]
    pub unsafe fn uint64_value_value(&self) -> *mut usize { &raw const self.simd128_value as *mut usize }

    /// kind is kInt64 or Int64ToBigInt.
    #[inline(always)]
    pub unsafe fn int64_value_value(&self) -> *mut isize { &raw const self.simd128_value as *mut isize }

    /// kind is kFloat
    #[inline(always)]
    pub unsafe fn float_value_value(&self) -> *mut Float32 { &raw const self.simd128_value as *mut Float32 }

    /// kind is kDouble or HoleyDouble
    #[inline(always)]
    pub unsafe fn double_value_value(&self) -> *mut Float64 { &raw const self.simd128_value as *mut Float64 }

    /// kind is DuplicatedObject or is_captured_object().
    #[inline(always)]
    pub unsafe fn materialization_info(&self) -> *mut MaterializedObjectInfo {
        &raw const self.simd128_value as *mut MaterializedObjectInfo
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TranslatedValueKind {
    Invalid,
    Tagged,
    Int32,
    Int64,
    Int64ToBigInt,
    Uint64ToBigInt,
    Uint32,
    Uint64,
    BoolBit,
    Float,
    Double,
    HoleyDouble,
    Simd128,
    /// Object captured by the escape analysis.
    /// The number of nested objects can be obtained
    /// with the DeferredObjectLength() method
    /// (the values of the nested objects follow
    /// this value in the depth-first order.)
    CapturedObject,
    /// Captured object with a single owner that cannot
    /// be a DuplicatedObject target or stored in
    /// MaterializedObjectStore.
    UniqueCapturedObject,
    /// Duplicated object of a deferred object.
    DuplicatedObject,
    CapturedStringConcat,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MaterializationState {
    Uninitialized,
    /// Storage for the object has been allocated (or
    /// enqueued for allocation).
    Allocated,
    /// The object has been initialized (or enqueued for
    /// initialization).
    Finished,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaterializedObjectInfo {
    pub id: i32,
    /// Applies only to is_captured_object() kinds.
    pub length: i32,
}

impl TranslatedValue {
    #[inline]
    pub unsafe fn new(container: *mut TranslatedState, kind: TranslatedValueKind) -> Self {
        Self {
            kind,
            materialization_state: MaterializationState::Uninitialized,
            container,
            storage: Handle::<HeapObject>::new(),
            simd128_value: rt::room!(Simd128),
        }
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> TranslatedValueKind { (*this).kind }

    #[inline]
    pub unsafe fn is_captured_object(this: *const Self) -> bool {
        matches!(Self::kind(this), TranslatedValueKind::CapturedObject)
            || matches!(Self::kind(this), TranslatedValueKind::UniqueCapturedObject)
    }

    #[inline]
    pub unsafe fn materialization_state(this: *const Self) -> MaterializationState { (*this).materialization_state }

    #[inline]
    pub unsafe fn set_storage(this: *mut Self, storage: Handle<HeapObject>) { (*this).storage = storage; }

    #[inline]
    pub unsafe fn mark_finished(this: *mut Self) { (*this).materialization_state = MaterializationState::Finished; }

    #[inline]
    pub unsafe fn mark_allocated(this: *mut Self) { (*this).materialization_state = MaterializationState::Allocated; }

    #[inline]
    pub unsafe fn mark_unique_captured_object(this: *mut Self) {
        (*this).kind = TranslatedValueKind::UniqueCapturedObject;
    }

    #[inline]
    pub unsafe fn storage(this: *mut Self) -> Handle<HeapObject> { (*this).storage }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TranslatedFrame {
    pub kind: TranslatedFrameKind,
    pub bytecode_offset: BytecodeOffset,
    pub raw_shared_info: Tagged<SharedFunctionInfo>,
    pub raw_bytecode_array: Tagged<BytecodeArray>,
    pub height: u32,
    pub return_value_offset: i32,
    pub return_value_count: i32,
    pub formal_parameter_count: i32,
    pub handle_state: HandleState,
    pub values: SmallVector<TranslatedValue, 8>,
    /// Only for Kind == JSToWasmBuiltinContinuation
    pub return_kind: optional<ValueKind>,
    /// Only for Kind == kLiftOffFunction
    pub wasm_function_index: i32,
}

impl TranslatedFrame {
    #[inline(always)]
    pub unsafe fn shared_info_value(&self) -> *mut Handle<SharedFunctionInfo> {
        &raw const self.raw_shared_info as *mut Handle<SharedFunctionInfo>
    }

    #[inline(always)]
    pub unsafe fn bytecode_array_value(&self) -> *mut Handle<BytecodeArray> {
        &raw const self.raw_bytecode_array as *mut Handle<BytecodeArray>
    }
}

impl TranslatedFrame {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).kind = (*other).kind;
        (*this).bytecode_offset = (*other).bytecode_offset;
        *(&raw mut (*this).raw_shared_info as *mut TranslatedFrameUnion) =
            *(&raw mut (*other).raw_shared_info as *mut TranslatedFrameUnion);
        *(&raw mut (*this).raw_bytecode_array as *mut TranslatedFrameUnion_2) =
            *(&raw mut (*other).raw_bytecode_array as *mut TranslatedFrameUnion_2);
        (*this).height = (*other).height;
        (*this).return_value_offset = (*other).return_value_offset;
        (*this).return_value_count = (*other).return_value_count;
        (*this).formal_parameter_count = (*other).formal_parameter_count;
        (*this).handle_state = (*other).handle_state;
        <SmallVector<TranslatedValue, 8>>::construct_move_small_vector_move::<{ INLINE_SIZE_8 }>(
            &raw mut (*this).values,
            &raw mut (*other).values,
        );
        (*this).return_kind = (*other).return_kind;
        (*this).wasm_function_index = (*other).wasm_function_index;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <SmallVector<TranslatedValue, 8>>::destroy(&raw mut (*this).values); }
}

rt::forward!(TranslatedFrame as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TranslatedFrameKind {
    UnoptimizedFunction,
    InlinedExtraArguments,
    ConstructCreateStub,
    ConstructInvokeStub,
    BuiltinContinuation,
    WasmInlinedIntoJS,
    JSToWasmBuiltinContinuation,
    LiftoffFunction,
    JavaScriptBuiltinContinuation,
    JavaScriptBuiltinContinuationWithCatch,
    Invalid,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TranslatedFrameIterator {
    pub position: *mut TranslatedValue,
    pub input_index: i32,
}

impl TranslatedFrameIterator {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).input_index = (*this).input_index.wrapping_add(1);
        TranslatedFrame::advance_iterator(&raw mut (*this).position);
        this
    }

    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self {
        let original = Self::new((*this).position, (*this).input_index);
        (*this).input_index = (*this).input_index.wrapping_add(1);
        TranslatedFrame::advance_iterator(&raw mut (*this).position);
        original
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        // Ignore {input_index} for equality.
        self.position == other.position
    }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut TranslatedValue { (*this).position }

    #[inline]
    pub unsafe fn arrow_mut(this: *mut Self) -> *mut TranslatedValue { (*this).position }

    #[inline]
    pub unsafe fn arrow(self) -> *const TranslatedValue { self.position }

    #[inline]
    pub unsafe fn input_index(self) -> i32 { self.input_index }

    #[inline]
    pub unsafe fn new(position: *mut TranslatedValue, input_index: i32) -> Self { Self { position, input_index } }
}

/// Object references are stored as either raw pointers (before Handlify is
/// called) or handles (afterward).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TranslatedFrameUnion {
    pub raw_shared_info: Tagged<SharedFunctionInfo>,
}

impl TranslatedFrameUnion {
    #[inline(always)]
    pub unsafe fn shared_info(&self) -> *mut Handle<SharedFunctionInfo> {
        &raw const self.raw_shared_info as *mut Handle<SharedFunctionInfo>
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TranslatedFrameUnion_2 {
    pub raw_bytecode_array: Tagged<BytecodeArray>,
}

impl TranslatedFrameUnion_2 {
    #[inline(always)]
    pub unsafe fn bytecode_array(&self) -> *mut Handle<BytecodeArray> {
        &raw const self.raw_bytecode_array as *mut Handle<BytecodeArray>
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HandleState {
    RawPointers,
    Handles,
}

impl TranslatedFrame {
    #[inline]
    pub unsafe fn is_java_script_frame(kind: TranslatedFrameKind) -> bool {
        matches!(kind, TranslatedFrameKind::UnoptimizedFunction)
            || Self::is_java_script_builtin_continuation_frame(kind)
    }

    #[inline]
    pub unsafe fn is_java_script_builtin_continuation_frame(kind: TranslatedFrameKind) -> bool {
        matches!(
            kind,
            TranslatedFrameKind::JavaScriptBuiltinContinuation
                | TranslatedFrameKind::JavaScriptBuiltinContinuationWithCatch
        )
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> TranslatedFrameKind { (*this).kind }

    #[inline]
    pub unsafe fn bytecode_offset(this: *const Self) -> BytecodeOffset { (*this).bytecode_offset }

    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> DirectHandle<SharedFunctionInfo> {
        let _cmp = cmp_eq_impl_handle_state((*this).handle_state, HandleState::Handles);
        rt::check!(_cmp, v8_fatal, c"handle_state_ == kHandles");
        DirectHandle::from_handle(*(*this).shared_info_value())
    }

    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> DirectHandle<BytecodeArray> {
        let _cmp = cmp_eq_impl_handle_state((*this).handle_state, HandleState::Handles);
        rt::check!(_cmp, v8_fatal, c"handle_state_ == kHandles");
        DirectHandle::from_handle(*(*this).bytecode_array_value())
    }

    /// TODO(jgruber): Simplify/clarify the semantics of this field. The name
    /// `height` is slightly misleading. Yes, this value is related to stack frame
    /// height, but must undergo additional mutations to arrive at the real stack
    /// frame height (e.g.: addition/subtraction of context, accumulator, fixed
    /// frame sizes, padding).
    #[inline]
    pub unsafe fn height(this: *const Self) -> u32 { (*this).height }

    #[inline]
    pub unsafe fn return_value_offset(this: *const Self) -> i32 { (*this).return_value_offset }

    #[inline]
    pub unsafe fn return_value_count(this: *const Self) -> i32 { (*this).return_value_count }

    #[inline]
    pub unsafe fn formal_parameter_count(this: *const Self) -> i32 { (*this).formal_parameter_count }

    #[inline]
    pub unsafe fn raw_shared_info(this: *const Self) -> Tagged<SharedFunctionInfo> {
        let _cmp = cmp_eq_impl_handle_state((*this).handle_state, HandleState::RawPointers);
        rt::check!(_cmp, v8_fatal, c"handle_state_ == kRawPointers");
        check!(!(*this).raw_shared_info.base.is_null(), c"!raw_shared_info_.is_null()");
        (*this).raw_shared_info
    }

    #[inline]
    pub unsafe fn raw_bytecode_array(this: *const Self) -> Tagged<BytecodeArray> {
        let _cmp = cmp_eq_impl_handle_state((*this).handle_state, HandleState::RawPointers);
        rt::check!(_cmp, v8_fatal, c"handle_state_ == kRawPointers");
        check!(!(*this).raw_bytecode_array.base.is_null(), c"!raw_bytecode_array_.is_null()");
        (*this).raw_bytecode_array
    }
}

impl TranslatedFrameIterator {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).position = (*other).position;
        (*this).input_index = (*other).input_index;
        this
    }
}

impl TranslatedFrame {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> TranslatedFrameIterator {
        TranslatedFrameIterator::new(<SmallVector<TranslatedValue, 8>>::begin_mut(&raw mut (*this).values), 0)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> TranslatedFrameIterator {
        TranslatedFrameIterator::new(<SmallVector<TranslatedValue, 8>>::end_mut(&raw mut (*this).values), 0)
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut TranslatedValue {
        <SmallVector<TranslatedValue, 8>>::front(&raw mut (*this).values)
    }

    /// Only for Kind == JSToWasmBuiltinContinuation
    #[inline]
    pub unsafe fn wasm_call_return_kind(this: *const Self) -> optional<ValueKind> { (*this).return_kind }

    #[inline]
    pub unsafe fn wasm_function_index(this: *const Self) -> i32 { (*this).wasm_function_index }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: TranslatedFrameKind,
        raw_shared_info: Tagged<SharedFunctionInfo>,
        raw_bytecode_array: Tagged<BytecodeArray>,
        height: u32,
        return_value_offset: i32,
        return_value_count: i32,
    ) {
        (*this).kind = kind;
        (*this).bytecode_offset = BytecodeOffset::none();
        (*this).raw_shared_info = raw_shared_info;
        (*this).raw_bytecode_array = raw_bytecode_array;
        (*this).height = height;
        (*this).return_value_offset = return_value_offset;
        (*this).return_value_count = return_value_count;
        (*this).formal_parameter_count = -1;
        (*this).handle_state = HandleState::RawPointers;
        <SmallVector<TranslatedValue, 8>>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).values);
        (*this).return_kind = optional::<ValueKind>::new_value_kind();
        (*this).wasm_function_index = -1;
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, value: *const TranslatedValue) {
        <SmallVector<TranslatedValue, 8>>::push_back(&raw mut (*this).values, *value);
    }

    #[inline]
    pub unsafe fn value_at(this: *mut Self, index: i32) -> *mut TranslatedValue {
        <SmallVector<TranslatedValue, 8>>::index_mut(&raw mut (*this).values, index as usize)
    }
}

impl rt::Destroy for TranslatedFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut TranslatedFrame) { TranslatedFrame::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationLiteralProvider {
    pub literals_on_heap: Tagged<DeoptimizationLiteralArray>,
    pub literals_off_heap: vector<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>,
}

impl DeoptimizationLiteralProvider {
    #[inline]
    pub unsafe fn get_on_heap_literals(this: *const Self) -> Tagged<DeoptimizationLiteralArray> {
        (*this).literals_on_heap
    }
}

impl rt::Destroy for DeoptimizationLiteralProvider {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeoptimizationLiteralProvider) { DeoptimizationLiteralProvider::destroy(this) }
}

// Auxiliary class for translating deoptimization values.
// Typical usage sequence:
//
// 1. Construct the instance. This will involve reading out the translations
//    and resolving them to values using the supplied frame pointer and
//    machine state (registers). This phase is guaranteed not to allocate
//    and not to use any HandleScope. Any object pointers will be stored raw.
//
// 2. Handlify pointers. This will convert all the raw pointers to handles.
//
// 3. Reading out the frame values.
//
// Note: After the instance is constructed, it is possible to iterate over
// the values eagerly.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TranslatedState {
    pub purpose: TranslatedStatePurpose,
    pub frames: SmallVector<TranslatedFrame, 3>,
    pub isolate: *mut Isolate,
    pub stack_frame_pointer: usize,
    pub formal_parameter_count: u32,
    pub actual_argument_count: u32,
    pub object_positions: vector<ObjectPosition, allocator<ObjectPosition>>,
    pub feedback_vector_handle: Handle<FeedbackVector>,
    pub feedback_vector: Tagged<FeedbackVector>,
    pub feedback_slot: FeedbackSlot,
}

impl TranslatedState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<ObjectPosition, allocator<ObjectPosition>>::destroy(&raw mut (*this).object_positions);
        <SmallVector<TranslatedFrame, 3>>::destroy_2(&raw mut (*this).frames);
    }
}

/// See the description of the constructors for an explanation of the two
/// purposes. The only actual difference is that in the FrameInspection case
/// extra work is needed to not violate assumptions made by left-trimming.  For
/// details, see the code around replace_elements_array_with_copy.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TranslatedStatePurpose {
    Deoptimization,
    FrameInspection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPosition {
    pub frame_index: i32,
    pub value_index: i32,
}

impl TranslatedState {
    // There are two constructors, each for a different purpose:

    /// The default constructor is for the purpose of deoptimizing an optimized
    /// frame (replacing it with one or several unoptimized frames). It is used by
    /// the Deoptimizer.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).purpose = TranslatedStatePurpose::Deoptimization;
        <SmallVector<TranslatedFrame, 3>>::construct::<{ INLINE_SIZE_3 }>(&raw mut (*this).frames);
        (*this).isolate = std::ptr::null_mut::<Isolate>();
        (*this).stack_frame_pointer = NULL_ADDRESS;
        (*this).object_positions = vector::<ObjectPosition, allocator<ObjectPosition>>::new();
        (*this).feedback_vector_handle = Handle::<FeedbackVector>::new();
        (*this).feedback_vector = <Tagged<FeedbackVector>>::new();
        (*this).feedback_slot = FeedbackSlot::new();
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut TranslatedFrame {
        <SmallVector<TranslatedFrame, 3>>::begin_mut(&raw mut (*this).frames)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut TranslatedFrame {
        <SmallVector<TranslatedFrame, 3>>::end_mut(&raw mut (*this).frames)
    }

    #[inline]
    pub unsafe fn frames(this: *mut Self) -> *mut SmallVector<TranslatedFrame, 3> { &raw mut (*this).frames }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }
}

impl rt::Destroy for TranslatedState {
    #[inline(always)]
    unsafe fn destroy(this: *mut TranslatedState) { TranslatedState::destroy(this) }
}

/// Return kind encoding for a Wasm function returning void.
pub const NO_WASM_RETURN_KIND: i32 = -1;

/// TODO(jgruber): This duplicates decoding logic already present in
/// TranslatedState/TranslatedFrame. Deduplicate into one class, e.g. by basing
/// printing off TranslatedFrame.
pub unsafe fn deoptimization_frame_translation_print_single_opcode(
    os: *mut ostream,
    opcode: TranslationOpcode,
    iterator: *mut DeoptimizationFrameTranslationIterator,
    protected_literal_array: Tagged<ProtectedFixedArray>,
    literal_array: Tagged<DeoptimizationLiteralArray>,
) {
    rt::local!(converter = NameConverter::construct());
    match opcode {
        TranslationOpcode::BEGIN_WITH_FEEDBACK
        | TranslationOpcode::BEGIN_WITHOUT_FEEDBACK
        | TranslationOpcode::MATCH_PREVIOUS_TRANSLATION => {
            DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator); // Skip the lookback distance.
            let frame_count = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            let jsframe_count = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            print_str(
                ostream::shl_i32(
                    print_str(
                        ostream::shl_i32(print_str(os, c"{frame count=".as_ptr()), frame_count),
                        c", js frame count=".as_ptr(),
                    ),
                    jsframe_count,
                ),
                c"}".as_ptr(),
            );
        }
        TranslationOpcode::INTERPRETED_FRAME_WITH_RETURN | TranslationOpcode::INTERPRETED_FRAME_WITHOUT_RETURN => {
            let bytecode_offset = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            let shared_info_id = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            let bytecode_array_id = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            let height = DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator);
            let mut return_value_offset: i32 = 0;
            let mut return_value_count: i32 = 0;
            if matches!(opcode, TranslationOpcode::INTERPRETED_FRAME_WITH_RETURN) {
                return_value_offset = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
                return_value_count = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            }
            let shared_info = DeoptimizationLiteralArray::get(literal_array.arrow(), shared_info_id);
            let bytecode_array = TaggedArrayBaseProtectedFixedArray::get(
                protected_literal_array.arrow() as *const TaggedArrayBaseProtectedFixedArray,
                bytecode_array_id as u32,
            )
            .base;
            print_str(
                ostream::shl_i32(
                    print_str(
                        ostream::shl_i32(
                            print_str(
                                ostream::shl_u32(
                                    print_str(
                                        print_brief(
                                            print_str(
                                                print_str(
                                                    print_str(
                                                        ostream::shl_i32(
                                                            print_str(os, c"{bytecode_offset=".as_ptr()),
                                                            bytecode_offset,
                                                        ),
                                                        c", function=".as_ptr(),
                                                    ),
                                                    rt::scoped(SharedFunctionInfo::debug_name_c_str(
                                                        cast::<
                                                            TaggedObject,
                                                            Tagged<SharedFunctionInfo>,
                                                            SharedFunctionInfo,
                                                            Object,
                                                        >(
                                                            shared_info
                                                        )
                                                        .arrow(),
                                                    ))
                                                    .0
                                                    .get(),
                                                ),
                                                c", bytecode=".as_ptr(),
                                            ),
                                            &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                                                bytecode_array.base,
                                            ),
                                        ),
                                        c", height=".as_ptr(),
                                    ),
                                    height,
                                ),
                                c", retval=@".as_ptr(),
                            ),
                            return_value_offset,
                        ),
                        c"(#".as_ptr(),
                    ),
                    return_value_count,
                ),
                c")}".as_ptr(),
            );
        }
        TranslationOpcode::WASM_INLINED_INTO_JS_FRAME => {
            let bailout_id = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            let shared_info_id = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            let shared_info = DeoptimizationLiteralArray::get(literal_array.arrow(), shared_info_id);
            let height = DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator);
            print_str(
                ostream::shl_u32(
                    print_str(
                        print_str(
                            print_str(
                                ostream::shl_i32(print_str(os, c"{bailout_id=".as_ptr()), bailout_id),
                                c", function=".as_ptr(),
                            ),
                            rt::scoped(SharedFunctionInfo::debug_name_c_str(
                                cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(
                                    shared_info,
                                )
                                .arrow(),
                            ))
                            .0
                            .get(),
                        ),
                        c", height=".as_ptr(),
                    ),
                    height,
                ),
                c"}".as_ptr(),
            );
        }
        TranslationOpcode::CONSTRUCT_CREATE_STUB_FRAME => {
            let shared_info_id = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            let shared_info = DeoptimizationLiteralArray::get(literal_array.arrow(), shared_info_id);
            let height = DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator);
            print_str(
                ostream::shl_u32(
                    print_str(
                        print_str(
                            print_str(os, c"{construct create stub, function=".as_ptr()),
                            rt::scoped(SharedFunctionInfo::debug_name_c_str(
                                cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(
                                    shared_info,
                                )
                                .arrow(),
                            ))
                            .0
                            .get(),
                        ),
                        c", height=".as_ptr(),
                    ),
                    height,
                ),
                c"}".as_ptr(),
            );
        }
        TranslationOpcode::CONSTRUCT_INVOKE_STUB_FRAME => {
            let shared_info_id = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            let shared_info = DeoptimizationLiteralArray::get(literal_array.arrow(), shared_info_id);
            print_str(
                print_str(
                    print_str(os, c"{construct invoke stub, function=".as_ptr()),
                    rt::scoped(SharedFunctionInfo::debug_name_c_str(
                        cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(shared_info)
                            .arrow(),
                    ))
                    .0
                    .get(),
                ),
                c"}".as_ptr(),
            );
        }
        TranslationOpcode::BUILTIN_CONTINUATION_FRAME
        | TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_FRAME
        | TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME => {
            let bailout_id = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            let shared_info_id = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            let shared_info = DeoptimizationLiteralArray::get(literal_array.arrow(), shared_info_id);
            let height = DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator);
            print_str(
                ostream::shl_u32(
                    print_str(
                        print_str(
                            print_str(
                                ostream::shl_i32(print_str(os, c"{bailout_id=".as_ptr()), bailout_id),
                                c", function=".as_ptr(),
                            ),
                            rt::scoped(SharedFunctionInfo::debug_name_c_str(
                                cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(
                                    shared_info,
                                )
                                .arrow(),
                            ))
                            .0
                            .get(),
                        ),
                        c", height=".as_ptr(),
                    ),
                    height,
                ),
                c"}".as_ptr(),
            );
        }
        TranslationOpcode::JS_TO_WASM_BUILTIN_CONTINUATION_FRAME => {
            let bailout_id = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            let shared_info_id = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            let shared_info = DeoptimizationLiteralArray::get(literal_array.arrow(), shared_info_id);
            let height = DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator);
            let wasm_return_type = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            print_str(
                ostream::shl_i32(
                    print_str(
                        ostream::shl_u32(
                            print_str(
                                print_str(
                                    print_str(
                                        ostream::shl_i32(print_str(os, c"{bailout_id=".as_ptr()), bailout_id),
                                        c", function=".as_ptr(),
                                    ),
                                    rt::scoped(SharedFunctionInfo::debug_name_c_str(
                                        cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(
                                            shared_info,
                                        )
                                        .arrow(),
                                    ))
                                    .0
                                    .get(),
                                ),
                                c", height=".as_ptr(),
                            ),
                            height,
                        ),
                        c", wasm_return_type=".as_ptr(),
                    ),
                    wasm_return_type,
                ),
                c"}".as_ptr(),
            );
        }
        TranslationOpcode::LIFTOFF_FRAME => {
            let bailout_id = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            let height = DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator);
            let function_id =
                DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator);
            print_str(
                ostream::shl_u32(
                    print_str(
                        ostream::shl_u32(
                            print_str(
                                ostream::shl_i32(print_str(os, c"{bailout_id=".as_ptr()), bailout_id),
                                c", height=".as_ptr(),
                            ),
                            height,
                        ),
                        c", function_id=".as_ptr(),
                    ),
                    function_id,
                ),
                c"}".as_ptr(),
            );
        }
        TranslationOpcode::INLINED_EXTRA_ARGUMENTS => {
            let shared_info_id = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            let shared_info = DeoptimizationLiteralArray::get(literal_array.arrow(), shared_info_id);
            let height = DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator);
            let parameter_count =
                DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator);
            print_str(
                ostream::shl_u32(
                    print_str(
                        ostream::shl_u32(
                            print_str(
                                print_str(
                                    print_str(os, c"{function=".as_ptr()),
                                    rt::scoped(SharedFunctionInfo::debug_name_c_str(
                                        cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(
                                            shared_info,
                                        )
                                        .arrow(),
                                    ))
                                    .0
                                    .get(),
                                ),
                                c", height=".as_ptr(),
                            ),
                            height,
                        ),
                        c", parameter_count=".as_ptr(),
                    ),
                    parameter_count,
                ),
                c"}".as_ptr(),
            );
        }
        TranslationOpcode::REGISTER => {
            let reg_code =
                DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator) as i32;
            print_str(
                print_str(print_str(os, c"{input=".as_ptr()), NameConverter::name_of_cpu_register(converter, reg_code)),
                c"}".as_ptr(),
            );
        }
        TranslationOpcode::INT32_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator) as i32;
            print_str(
                print_str(print_str(os, c"{input=".as_ptr()), NameConverter::name_of_cpu_register(converter, reg_code)),
                c" (int32)}".as_ptr(),
            );
        }
        TranslationOpcode::INT64_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator) as i32;
            print_str(
                print_str(print_str(os, c"{input=".as_ptr()), NameConverter::name_of_cpu_register(converter, reg_code)),
                c" (int64)}".as_ptr(),
            );
        }
        TranslationOpcode::SIGNED_BIGINT64_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator) as i32;
            print_str(
                print_str(print_str(os, c"{input=".as_ptr()), NameConverter::name_of_cpu_register(converter, reg_code)),
                c" (signed bigint64)}".as_ptr(),
            );
        }
        TranslationOpcode::UNSIGNED_BIGINT64_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator) as i32;
            print_str(
                print_str(print_str(os, c"{input=".as_ptr()), NameConverter::name_of_cpu_register(converter, reg_code)),
                c" (unsigned bigint64)}".as_ptr(),
            );
        }
        TranslationOpcode::UINT32_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator) as i32;
            print_str(
                print_str(print_str(os, c"{input=".as_ptr()), NameConverter::name_of_cpu_register(converter, reg_code)),
                c" (uint32)}".as_ptr(),
            );
        }
        TranslationOpcode::BOOL_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator) as i32;
            print_str(
                print_str(print_str(os, c"{input=".as_ptr()), NameConverter::name_of_cpu_register(converter, reg_code)),
                c" (bool)}".as_ptr(),
            );
        }
        TranslationOpcode::FLOAT_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator) as i32;
            print_str(
                print_register::<XMMRegister>(
                    print_str(os, c"{input=".as_ptr()),
                    RegisterBase::<XMMRegister>::from_code(reg_code as i8),
                ),
                c"}".as_ptr(),
            );
        }
        TranslationOpcode::DOUBLE_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator) as i32;
            print_str(
                print_register::<XMMRegister>(
                    print_str(os, c"{input=".as_ptr()),
                    RegisterBase::<XMMRegister>::from_code(reg_code as i8),
                ),
                c"}".as_ptr(),
            );
        }
        TranslationOpcode::HOLEY_DOUBLE_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator) as i32;
            print_str(
                print_register::<XMMRegister>(
                    print_str(os, c"{input=".as_ptr()),
                    RegisterBase::<XMMRegister>::from_code(reg_code as i8),
                ),
                c" (holey)}".as_ptr(),
            );
        }
        TranslationOpcode::SIMD128_REGISTER => {
            let reg_code =
                DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator) as i32;
            print_str(
                print_register::<XMMRegister>(
                    print_str(os, c"{input=".as_ptr()),
                    RegisterBase::<XMMRegister>::from_code(reg_code as i8),
                ),
                c" (Simd128)}".as_ptr(),
            );
        }
        TranslationOpcode::TAGGED_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            print_str(ostream::shl_i32(print_str(os, c"{input=".as_ptr()), input_slot_index), c"}".as_ptr());
        }
        TranslationOpcode::INT32_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            print_str(ostream::shl_i32(print_str(os, c"{input=".as_ptr()), input_slot_index), c" (int32)}".as_ptr());
        }
        TranslationOpcode::INT64_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            print_str(ostream::shl_i32(print_str(os, c"{input=".as_ptr()), input_slot_index), c" (int64)}".as_ptr());
        }
        TranslationOpcode::SIGNED_BIGINT64_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            print_str(
                ostream::shl_i32(print_str(os, c"{input=".as_ptr()), input_slot_index),
                c" (signed bigint64)}".as_ptr(),
            );
        }
        TranslationOpcode::UNSIGNED_BIGINT64_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            print_str(
                ostream::shl_i32(print_str(os, c"{input=".as_ptr()), input_slot_index),
                c" (unsigned bigint64)}".as_ptr(),
            );
        }
        TranslationOpcode::UINT32_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            print_str(ostream::shl_i32(print_str(os, c"{input=".as_ptr()), input_slot_index), c" (uint32)}".as_ptr());
        }
        TranslationOpcode::BOOL_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            print_str(ostream::shl_i32(print_str(os, c"{input=".as_ptr()), input_slot_index), c" (bool)}".as_ptr());
        }
        TranslationOpcode::FLOAT_STACK_SLOT
        | TranslationOpcode::DOUBLE_STACK_SLOT
        | TranslationOpcode::SIMD128_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            print_str(ostream::shl_i32(print_str(os, c"{input=".as_ptr()), input_slot_index), c"}".as_ptr());
        }
        TranslationOpcode::HOLEY_DOUBLE_STACK_SLOT => {
            let input_slot_index = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            print_str(ostream::shl_i32(print_str(os, c"{input=".as_ptr()), input_slot_index), c" (holey)}".as_ptr());
        }
        TranslationOpcode::OPTIMIZED_OUT => {
            print_str(os, c"{optimized_out}}".as_ptr());
        }
        TranslationOpcode::LITERAL => {
            let literal_index = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            let literal_value = DeoptimizationLiteralArray::get(literal_array.arrow(), literal_index);
            print_str(
                print_brief(
                    print_str(ostream::shl_i32(print_str(os, c"{literal_id=".as_ptr()), literal_index), c" (".as_ptr()),
                    &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(literal_value.base),
                ),
                c")}".as_ptr(),
            );
        }
        TranslationOpcode::DOUBLE_LITERAL | TranslationOpcode::HOLEY_DOUBLE_LITERAL => {
            let low = DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator);
            let high = DeoptTranslationIterator::next_operand_unsigned(iterator as *mut DeoptTranslationIterator);
            let value = Float64::from_bits(((high as usize) << 32) | low as usize);
            print_str(
                print_str(
                    print_str(
                        ostream::shl_2(
                            ostream::shl_usize(
                                ostream::shl_2(
                                    print_str(
                                        ostream::shl_f64(
                                            print_str(os, c"{double_literal=".as_ptr()),
                                            Float64::get_scalar(&raw const value),
                                        ),
                                        c" (0x".as_ptr(),
                                    ),
                                    Some(hex),
                                ),
                                value.get_bits(),
                            ),
                            Some(dec),
                        ),
                        c")".as_ptr(),
                    ),
                    if matches!(opcode, TranslationOpcode::HOLEY_DOUBLE_LITERAL) {
                        c" (holey)".as_ptr()
                    } else {
                        rt::EMPTY.as_ptr()
                    },
                ),
                c"}".as_ptr(),
            );
        }
        TranslationOpcode::DUPLICATED_OBJECT => {
            let object_index = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            print_str(ostream::shl_i32(print_str(os, c"{object_index=".as_ptr()), object_index), c"}".as_ptr());
        }
        TranslationOpcode::ARGUMENTS_ELEMENTS => {
            let arguments_type = CreateArgumentsType::from_raw(DeoptTranslationIterator::next_operand(
                iterator as *mut DeoptTranslationIterator,
            ) as u8);
            print_str(
                print_create_arguments_type(print_str(os, c"{arguments_type=".as_ptr()), arguments_type),
                c"}".as_ptr(),
            );
        }
        TranslationOpcode::ARGUMENTS_LENGTH => {
            print_str(os, c"{arguments_length}".as_ptr());
        }
        TranslationOpcode::REST_LENGTH => {
            print_str(os, c"{rest_length}".as_ptr());
        }
        TranslationOpcode::CAPTURED_OBJECT => {
            let args_length = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            print_str(ostream::shl_i32(print_str(os, c"{length=".as_ptr()), args_length), c"}".as_ptr());
        }
        TranslationOpcode::STRING_CONCAT => {
            print_str(os, c"{string_concat}".as_ptr());
        }
        TranslationOpcode::UPDATE_FEEDBACK => {
            let literal_index = DeoptTranslationIterator::next_operand(iterator as *mut DeoptTranslationIterator);
            let slot = FeedbackSlot::with_id(DeoptTranslationIterator::next_operand(
                iterator as *mut DeoptTranslationIterator,
            ));
            print_str(
                print_feedback_slot(
                    print_str(
                        ostream::shl_i32(print_str(os, c"{feedback={vector_index=".as_ptr()), literal_index),
                        c", slot=".as_ptr(),
                    ),
                    slot,
                ),
                c"}}".as_ptr(),
            );
        }
    }
    print_str(os, c"\n".as_ptr());
}

impl TranslatedValue {
    pub unsafe fn new_deferred_object(container: *mut TranslatedState, length: i32, object_index: i32) -> Self {
        let mut slot = Self::new(container, TranslatedValueKind::CapturedObject);
        *slot.materialization_info() = MaterializedObjectInfo { id: object_index, length };
        slot
    }

    pub unsafe fn new_duplicate_object(container: *mut TranslatedState, id: i32) -> Self {
        let mut slot = Self::new(container, TranslatedValueKind::DuplicatedObject);
        *slot.materialization_info() = MaterializedObjectInfo { id, length: -1 };
        slot
    }

    pub unsafe fn new_string_concat(container: *mut TranslatedState, id: i32) -> Self {
        let mut slot = Self::new(container, TranslatedValueKind::CapturedStringConcat);
        *slot.materialization_info() = MaterializedObjectInfo { id, length: -1 };
        slot
    }

    pub unsafe fn new_float(container: *mut TranslatedState, value: Float32) -> Self {
        let mut slot = Self::new(container, TranslatedValueKind::Float);
        *slot.float_value_value() = value;
        slot
    }

    pub unsafe fn new_double(container: *mut TranslatedState, value: Float64) -> Self {
        let mut slot = Self::new(container, TranslatedValueKind::Double);
        *slot.double_value_value() = value;
        slot
    }

    pub unsafe fn new_holey_double(container: *mut TranslatedState, value: Float64) -> Self {
        let mut slot = Self::new(container, TranslatedValueKind::HoleyDouble);
        *slot.double_value_value() = value;
        slot
    }

    pub unsafe fn new_simd128(container: *mut TranslatedState, value: Simd128) -> Self {
        let mut slot = Self::new(container, TranslatedValueKind::Simd128);
        slot.simd128_value = value;
        slot
    }

    pub unsafe fn new_int32(container: *mut TranslatedState, value: i32) -> Self {
        let mut slot = Self::new(container, TranslatedValueKind::Int32);
        *slot.int32_value_value() = value;
        slot
    }

    pub unsafe fn new_int64(container: *mut TranslatedState, value: isize) -> Self {
        let mut slot = Self::new(container, TranslatedValueKind::Int64);
        *slot.int64_value_value() = value;
        slot
    }

    pub unsafe fn new_int64_to_bigint(container: *mut TranslatedState, value: isize) -> Self {
        let mut slot = Self::new(container, TranslatedValueKind::Int64ToBigInt);
        *slot.int64_value_value() = value;
        slot
    }

    pub unsafe fn new_uint64_to_bigint(container: *mut TranslatedState, value: usize) -> Self {
        let mut slot = Self::new(container, TranslatedValueKind::Uint64ToBigInt);
        *slot.uint64_value_value() = value;
        slot
    }

    pub unsafe fn new_uint32(container: *mut TranslatedState, value: u32) -> Self {
        let mut slot = Self::new(container, TranslatedValueKind::Uint32);
        *slot.uint32_value_value() = value;
        slot
    }

    pub unsafe fn new_uint64(container: *mut TranslatedState, value: usize) -> Self {
        let mut slot = Self::new(container, TranslatedValueKind::Uint64);
        *slot.uint64_value_value() = value;
        slot
    }

    pub unsafe fn new_bool(container: *mut TranslatedState, value: u32) -> Self {
        let mut slot = Self::new(container, TranslatedValueKind::BoolBit);
        *slot.uint32_value_value() = value;
        slot
    }

    pub unsafe fn new_tagged(container: *mut TranslatedState, literal: TaggedObject) -> Self {
        let mut slot = Self::new(container, TranslatedValueKind::Tagged);
        *slot.raw_literal_value() = literal;
        slot
    }

    pub unsafe fn new_invalid(container: *mut TranslatedState) -> Self {
        Self::new(container, TranslatedValueKind::Invalid)
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { TranslatedState::isolate((*this).container) }

    /// Checked accessors for the union members.
    pub unsafe fn raw_literal(this: *const Self) -> TaggedObject { *(*this).raw_literal_value() }

    pub unsafe fn int32_value(this: *const Self) -> i32 { *(*this).int32_value_value() }

    pub unsafe fn int64_value(this: *const Self) -> isize { *(*this).int64_value_value() }

    pub unsafe fn uint64_value(this: *const Self) -> usize { *(*this).uint64_value_value() }

    pub unsafe fn uint32_value(this: *const Self) -> u32 { *(*this).uint32_value_value() }

    pub unsafe fn float_value(this: *const Self) -> Float32 { *(*this).float_value_value() }

    pub unsafe fn double_value(this: *const Self) -> Float64 { *(*this).double_value_value() }

    pub unsafe fn simd_value(this: *const Self) -> Simd128 {
        let _cmp = cmp_eq_impl_translated_value_kind(Self::kind(this), TranslatedValueKind::Simd128);
        rt::check!(_cmp, v8_fatal, c"kind() == kSimd128");
        (*this).simd128_value
    }

    pub unsafe fn object_length(this: *const Self) -> i32 { (*(*this).materialization_info()).length }

    pub unsafe fn object_index(this: *const Self) -> i32 { (*(*this).materialization_info()).id }

    /// Allocation-free getter of the value.
    /// Returns ReadOnlyRoots::arguments_marker() if allocation would be necessary
    /// to get the value. In the case of numbers, returns a Smi if possible.
    pub unsafe fn get_raw_value(this: *const Self) -> TaggedObject {
        // If we have a value, return it.
        if matches!(Self::materialization_state(this), MaterializationState::Finished) {
            let mut smi: i32 = 0;
            if is_heap_number_heap_object((*this).storage.deref_heap_object())
                && double_to_smi_integer(
                    Object::number_value_object(TaggedObject::from_tagged_impl(
                        (*this).storage.deref_heap_object().base,
                    )),
                    &raw mut smi,
                )
            {
                return TaggedObject::from_tagged_impl(Smi::from_int(smi).base);
            }
            return TaggedObject::from_tagged_impl((*this).storage.deref_heap_object().base);
        }
        // Otherwise, do a best effort to get the value without allocation.
        let on = Self::kind(this);
        match on {
            TranslatedValueKind::Tagged => return Self::raw_literal(this),
            TranslatedValueKind::Int32 => {
                let is_smi = Smi::is_valid::<i32>(Self::int32_value(this));
                if is_smi {
                    return TaggedObject::from_tagged_impl(Smi::from_int(Self::int32_value(this)).base);
                }
            }
            TranslatedValueKind::Int64 => {
                let is_smi = Self::int64_value(this) >= Smi::MIN_VALUE as isize
                    && Self::int64_value(this) <= Smi::MAX_VALUE as isize;
                if is_smi {
                    return TaggedObject::from_tagged_impl(Smi::from_intptr(Self::int64_value(this)).base);
                }
            }
            TranslatedValueKind::Int64ToBigInt => {
                // Return the arguments marker.
            }
            TranslatedValueKind::Uint32 => {
                let is_smi = Self::uint32_value(this) as usize <= Smi::MAX_VALUE as usize;
                if is_smi {
                    return TaggedObject::from_tagged_impl(Smi::from_int(Self::uint32_value(this) as i32).base);
                }
            }
            TranslatedValueKind::BoolBit => {
                if Self::uint32_value(this) == 0 {
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(Self::isolate(this)).false_value().base.base.base,
                    );
                } else {
                    check_eq_2!(1, Self::uint32_value(this), c"1U == uint32_value()");
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(Self::isolate(this)).true_value().base.base.base,
                    );
                }
            }
            TranslatedValueKind::Float => {
                let mut smi: i32 = 0;
                if double_to_smi_integer(Float32::get_scalar(&Self::float_value(this)) as f64, &raw mut smi) {
                    return TaggedObject::from_tagged_impl(Smi::from_int(smi).base);
                }
            }
            TranslatedValueKind::HoleyDouble | TranslatedValueKind::Double => {
                if on == TranslatedValueKind::HoleyDouble {
                    // V8_ENABLE_UNDEFINED_DOUBLE
                    if Self::double_value(this).is_hole_nan() || Self::double_value(this).is_undefined_nan() {
                        // Hole NaNs and undefined NaNs that made it to here represent the
                        // undefined value.
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(Self::isolate(this)).undefined_value().base.base.base,
                        );
                    }
                }
                let mut smi: i32 = 0;
                if double_to_smi_integer(Float64::get_scalar(&Self::double_value(this)), &raw mut smi) {
                    return TaggedObject::from_tagged_impl(Smi::from_int(smi).base);
                }
            }
            _ => {}
        }
        // If we could not get the value without allocation, return the arguments
        // marker.
        TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(Self::isolate(this)).arguments_marker().base.base.base,
        )
    }

    pub unsafe fn set_initialized_storage(this: *mut Self, storage: Handle<HeapObject>) {
        (*this).storage = storage;
        (*this).materialization_state = MaterializationState::Finished;
    }

    /// Returns the value, possibly materializing it first (and the whole subgraph
    /// reachable from this value). In the case of numbers, returns a Smi if
    /// possible.
    pub unsafe fn get_value(this: *mut Self) -> Handle<Object> {
        let value = Handle::<Object>::with_object_object(Self::get_raw_value(this), Self::isolate(this));
        if matches!(Self::materialization_state(this), MaterializationState::Finished) {
            return value;
        }
        if is_smi_object(value.deref_object()) {
            // Even though stored as a Smi, this number might instead be needed as a
            // HeapNumber when materializing a JSObject with a field of HeapObject
            // representation. Since we don't have this information available here, we
            // just always allocate a HeapNumber and later extract the Smi again if we
            // don't need a HeapObject.
            Self::set_initialized_storage(
                this,
                Handle::<HeapObject>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                    Object::number_value_object(value.deref_object()),
                )),
            );
            return value;
        }
        if value.deref_object().base.ne(ReadOnlyRoots::from_isolate(Self::isolate(this))
            .arguments_marker()
            .base
            .base
            .base)
        {
            Self::set_initialized_storage(this, cast::<Handle<Object>, Handle<HeapObject>, HeapObject, Object>(value));
            return Handle::from_handle::<HeapObject>((*this).storage);
        }
        // Otherwise we have to materialize.

        if Self::is_captured_object(this) || matches!(Self::kind(this), TranslatedValueKind::DuplicatedObject) {
            // We need to materialize the object (or possibly even object graphs).
            // To make the object verifier happy, we materialize in two steps.

            // 1. Allocate storage for reachable objects. This makes sure that for
            //    each object we have allocated space on heap. The space will be
            //    a byte array that will be later initialized, or a fully
            //    initialized object if it is safe to allocate one that will
            //    pass the verifier.
            TranslatedState::ensure_object_allocated_at((*this).container, this);
            // 2. Initialize the objects. If we have allocated only byte arrays
            //    for some objects, we now overwrite the byte arrays with the
            //    correct object fields. Note that this phase does not allocate
            //    any new objects, so it does not trigger the object verifier.
            return Handle::from_handle::<HeapObject>(TranslatedState::initialize_object_at((*this).container, this));
        }
        if matches!(Self::kind(this), TranslatedValueKind::CapturedStringConcat) {
            // We need to materialize the string concatenation.
            return Handle::from_handle::<HeapObject>(TranslatedState::resolve_string_concat((*this).container, this));
        }
        let mut number: f64 = 0.0;
        let heap_object: Handle<HeapObject> = match Self::kind(this) {
            TranslatedValueKind::Int32 => {
                number = Self::int32_value(this) as f64;
                Handle::<HeapObject>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                    number,
                ))
            }
            TranslatedValueKind::Int64 => {
                number = Self::int64_value(this) as f64;
                Handle::<HeapObject>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                    number,
                ))
            }
            TranslatedValueKind::Int64ToBigInt => {
                Handle::<HeapObject>::from_handle::<BigInt>(BigInt::from_int64::<Isolate, Factory>(
                    Self::isolate(this),
                    Self::int64_value(this),
                    AllocationType::Young,
                ))
            }
            TranslatedValueKind::Uint64ToBigInt => {
                Handle::<HeapObject>::from_handle::<BigInt>(BigInt::from_uint64::<Isolate, Factory>(
                    Self::isolate(this),
                    Self::uint64_value(this),
                    AllocationType::Young,
                ))
            }
            TranslatedValueKind::Uint32 => {
                number = Self::uint32_value(this) as f64;
                Handle::<HeapObject>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                    number,
                ))
            }
            TranslatedValueKind::Float => {
                number = Float32::get_scalar(&Self::float_value(this)) as f64;
                Handle::<HeapObject>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                    number,
                ))
            }
            TranslatedValueKind::Double | TranslatedValueKind::HoleyDouble => {
                if Float64::is_nan(&Self::double_value(this)) {
                    number = f64::NAN;
                } else {
                    number = Float64::get_scalar(&Self::double_value(this));
                }
                Handle::<HeapObject>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                    number,
                ))
            }
            _ => unreachable!(),
        };
        Self::set_initialized_storage(this, heap_object);
        Handle::from_handle::<HeapObject>((*this).storage)
    }

    pub unsafe fn get_double_value(this: *mut Self) -> Float64 {
        match Self::kind(this) {
            TranslatedValueKind::Double | TranslatedValueKind::HoleyDouble => Self::double_value(this),
            TranslatedValueKind::Float => Float64::from_maybe_nan(Float32::get_scalar(&Self::float_value(this)) as f64),
            TranslatedValueKind::Int32 => Float64::with_value(Self::int32_value(this) as f64),
            TranslatedValueKind::Uint32 => Float64::with_value(Self::uint32_value(this) as f64),
            _ => {
                let value = DirectHandle::<Object>::from_handle(Self::get_value(this));
                if is_number(value.deref_object()) {
                    Float64::from_maybe_nan(Object::number_value_object(value.deref_object()))
                } else if value.is_identical_to::<Undefined>(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                    Self::isolate(this),
                )
                    as *mut FactoryBase<Factory>))
                {
                    Float64::undefined_nan()
                } else {
                    check!(
                        value.is_identical_to::<TheHole>(FactoryBase::<Factory>::the_hole_value(Isolate::factory(
                            Self::isolate(this)
                        )
                            as *mut FactoryBase<Factory>)),
                        c"value.is_identical_to(isolate()->factory()->the_hole_value())"
                    );
                    Float64::hole_nan()
                }
            }
        }
    }

    pub unsafe fn is_materialized_object(this: *const Self) -> bool {
        match Self::kind(this) {
            TranslatedValueKind::CapturedObject
            | TranslatedValueKind::UniqueCapturedObject
            | TranslatedValueKind::DuplicatedObject
            | TranslatedValueKind::CapturedStringConcat => true,
            _ => false,
        }
    }

    pub unsafe fn is_materializable_by_debugger(this: *const Self) -> bool {
        // At the moment, we only allow materialization of doubles.
        matches!(Self::kind(this), TranslatedValueKind::Double)
            || matches!(Self::kind(this), TranslatedValueKind::HoleyDouble)
    }

    pub unsafe fn get_children_count(this: *const Self) -> i32 {
        if Self::is_captured_object(this) {
            Self::object_length(this)
        } else if matches!(Self::kind(this), TranslatedValueKind::CapturedStringConcat) {
            1 + 1
        } else {
            0
        }
    }
}

impl TranslatedState {
    pub unsafe fn get_uint64_slot(fp: usize, slot_offset: i32) -> usize {
        *memory::<usize>(fp.wrapping_add(slot_offset as usize))
    }

    pub unsafe fn get_uint32_slot(fp: usize, slot_offset: i32) -> u32 {
        let address = fp.wrapping_add(slot_offset as usize);
        *memory::<u32>(address)
    }

    pub unsafe fn get_float_slot(fp: usize, slot_offset: i32) -> Float32 {
        Float32::from_bits(Self::get_uint32_slot(fp, slot_offset))
    }

    pub unsafe fn get_double_slot(fp: usize, slot_offset: i32) -> Float64 {
        Float64::from_bits(Self::get_uint64_slot(fp, slot_offset))
    }

    pub unsafe fn get_simd128_slot(fp: usize, slot_offset: i32) -> Simd128 {
        read_unaligned_value_2::<Simd128>(fp.wrapping_add(slot_offset as usize))
    }
}

impl TranslatedValue {
    pub unsafe fn handlify(this: *mut Self) {
        if matches!(Self::kind(this), TranslatedValueKind::Tagged) && is_heap_object(Self::raw_literal(this)) {
            Self::set_initialized_storage(
                this,
                Handle::<HeapObject>::with_object_heap_object(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(Self::raw_literal(this)),
                    Self::isolate(this),
                ),
            );
            *(*this).raw_literal_value() = TaggedObject::new();
        }
    }
}

impl TranslatedFrame {
    /// Constructor static methods.
    pub unsafe fn unoptimized_js_frame(
        ret: *mut Self,
        bytecode_offset: BytecodeOffset,
        shared_info: Tagged<SharedFunctionInfo>,
        bytecode_array: Tagged<BytecodeArray>,
        height: u32,
        return_value_offset: i32,
        return_value_count: i32,
    ) {
        Self::construct(
            ret,
            TranslatedFrameKind::UnoptimizedFunction,
            shared_info,
            bytecode_array,
            height,
            return_value_offset,
            return_value_count,
        );
        let _frame = rt::guard(ret);
        (*ret).bytecode_offset = bytecode_offset;
        core::mem::forget(_frame);
    }

    pub unsafe fn inlined_extra_arguments(
        ret: *mut Self,
        shared_info: Tagged<SharedFunctionInfo>,
        height: u32,
        formal_parameter_count: u32,
    ) {
        Self::construct(
            ret,
            TranslatedFrameKind::InlinedExtraArguments,
            shared_info,
            <Tagged<BytecodeArray>>::new(),
            height,
            0,
            0,
        );
        let _frame = rt::guard(ret);
        (*ret).formal_parameter_count = formal_parameter_count as i32;
        core::mem::forget(_frame);
    }

    pub unsafe fn construct_create_stub_frame(ret: *mut Self, shared_info: Tagged<SharedFunctionInfo>, height: u32) {
        Self::construct(
            ret,
            TranslatedFrameKind::ConstructCreateStub,
            shared_info,
            <Tagged<BytecodeArray>>::new(),
            height,
            0,
            0,
        );
    }

    pub unsafe fn construct_invoke_stub_frame(ret: *mut Self, shared_info: Tagged<SharedFunctionInfo>) {
        Self::construct(
            ret,
            TranslatedFrameKind::ConstructInvokeStub,
            shared_info,
            <Tagged<BytecodeArray>>::new(),
            0,
            0,
            0,
        );
    }

    pub unsafe fn builtin_continuation_frame(
        ret: *mut Self,
        bytecode_offset: BytecodeOffset,
        shared_info: Tagged<SharedFunctionInfo>,
        height: u32,
    ) {
        Self::construct(
            ret,
            TranslatedFrameKind::BuiltinContinuation,
            shared_info,
            <Tagged<BytecodeArray>>::new(),
            height,
            0,
            0,
        );
        let _frame = rt::guard(ret);
        (*ret).bytecode_offset = bytecode_offset;
        core::mem::forget(_frame);
    }

    pub unsafe fn wasm_inlined_into_js_frame(
        ret: *mut Self,
        bytecode_offset: BytecodeOffset,
        shared_info: Tagged<SharedFunctionInfo>,
        height: u32,
    ) {
        Self::construct(
            ret,
            TranslatedFrameKind::WasmInlinedIntoJS,
            shared_info,
            <Tagged<BytecodeArray>>::new(),
            height,
            0,
            0,
        );
        let _frame = rt::guard(ret);
        (*ret).bytecode_offset = bytecode_offset;
        core::mem::forget(_frame);
    }

    pub unsafe fn js_to_wasm_builtin_continuation_frame(
        ret: *mut Self,
        bytecode_offset: BytecodeOffset,
        shared_info: Tagged<SharedFunctionInfo>,
        height: u32,
        return_kind: optional<ValueKind>,
    ) {
        Self::construct(
            ret,
            TranslatedFrameKind::JSToWasmBuiltinContinuation,
            shared_info,
            <Tagged<BytecodeArray>>::new(),
            height,
            0,
            0,
        );
        let _frame = rt::guard(ret);
        (*ret).bytecode_offset = bytecode_offset;
        (*ret).return_kind = return_kind;
        core::mem::forget(_frame);
    }

    pub unsafe fn liftoff_frame(ret: *mut Self, bytecode_offset: BytecodeOffset, height: u32, function_index: u32) {
        // WebAssembly functions do not have a SharedFunctionInfo on the stack.
        // The deoptimizer has to recover the function-specific data based on the PC.
        let shared_info = <Tagged<SharedFunctionInfo>>::new();
        Self::construct(
            ret,
            TranslatedFrameKind::LiftoffFunction,
            shared_info,
            <Tagged<BytecodeArray>>::new(),
            height,
            0,
            0,
        );
        let _frame = rt::guard(ret);
        (*ret).bytecode_offset = bytecode_offset;
        (*ret).wasm_function_index = function_index as i32;
        core::mem::forget(_frame);
    }

    pub unsafe fn java_script_builtin_continuation_frame(
        ret: *mut Self,
        bytecode_offset: BytecodeOffset,
        shared_info: Tagged<SharedFunctionInfo>,
        height: u32,
    ) {
        Self::construct(
            ret,
            TranslatedFrameKind::JavaScriptBuiltinContinuation,
            shared_info,
            <Tagged<BytecodeArray>>::new(),
            height,
            0,
            0,
        );
        let _frame = rt::guard(ret);
        (*ret).bytecode_offset = bytecode_offset;
        core::mem::forget(_frame);
    }

    pub unsafe fn java_script_builtin_continuation_with_catch_frame(
        ret: *mut Self,
        bytecode_offset: BytecodeOffset,
        shared_info: Tagged<SharedFunctionInfo>,
        height: u32,
    ) {
        Self::construct(
            ret,
            TranslatedFrameKind::JavaScriptBuiltinContinuationWithCatch,
            shared_info,
            <Tagged<BytecodeArray>>::new(),
            height,
            0,
            0,
        );
        let _frame = rt::guard(ret);
        (*ret).bytecode_offset = bytecode_offset;
        core::mem::forget(_frame);
    }

    pub unsafe fn get_value_count(this: *const Self) -> i32 {
        // The function is added to all frame state descriptors in
        // InstructionSelector::add_inputs_to_frame_state_descriptor.
        match Self::kind(this) {
            TranslatedFrameKind::UnoptimizedFunction => {
                let parameter_count = BytecodeArray::parameter_count((*this).raw_bytecode_array.arrow()) as i32;
                (Self::height(this) as i32)
                    .wrapping_add(parameter_count)
                    .wrapping_add(THE_CONTEXT)
                    .wrapping_add(THE_FUNCTION)
                    .wrapping_add(THE_ACCUMULATOR)
            }
            TranslatedFrameKind::InlinedExtraArguments => (Self::height(this) as i32).wrapping_add(THE_FUNCTION),
            TranslatedFrameKind::ConstructCreateStub
            | TranslatedFrameKind::ConstructInvokeStub
            | TranslatedFrameKind::BuiltinContinuation
            | TranslatedFrameKind::JSToWasmBuiltinContinuation
            | TranslatedFrameKind::JavaScriptBuiltinContinuation
            | TranslatedFrameKind::JavaScriptBuiltinContinuationWithCatch => {
                (Self::height(this) as i32).wrapping_add(GET_VALUE_COUNT_THE_CONTEXT).wrapping_add(THE_FUNCTION)
            }
            TranslatedFrameKind::WasmInlinedIntoJS => (Self::height(this) as i32)
                .wrapping_add(TRANSLATED_FRAME_GET_VALUE_COUNT_THE_CONTEXT)
                .wrapping_add(THE_FUNCTION),
            TranslatedFrameKind::LiftoffFunction => Self::height(this) as i32,
            TranslatedFrameKind::Invalid => unreachable!(),
        }
    }
}

/// The function is added to all frame state descriptors in
/// InstructionSelector::add_inputs_to_frame_state_descriptor.
pub const THE_FUNCTION: i32 = 1;

pub const THE_CONTEXT: i32 = 1;

pub const THE_ACCUMULATOR: i32 = 1;

pub const GET_VALUE_COUNT_THE_CONTEXT: i32 = 1;

pub const TRANSLATED_FRAME_GET_VALUE_COUNT_THE_CONTEXT: i32 = 1;

impl TranslatedFrame {
    pub unsafe fn handlify(this: *mut Self, isolate: *mut Isolate) {
        let _cmp = cmp_eq_impl_handle_state((*this).handle_state, HandleState::RawPointers);
        rt::check!(_cmp, v8_fatal, c"handle_state_ == kRawPointers");
        if !(*this).raw_shared_info.base.is_null() {
            *(*this).shared_info_value() =
                handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>((*this).raw_shared_info, isolate);
        }
        if !(*this).raw_bytecode_array.base.is_null() {
            *(*this).bytecode_array_value() =
                handle::<Tagged<BytecodeArray>, BytecodeArray>((*this).raw_bytecode_array, isolate);
        }
        for value in rt::each(
            <SmallVector<TranslatedValue, 8>>::begin_mut(&raw mut (*this).values),
            <SmallVector<TranslatedValue, 8>>::end_mut(&raw mut (*this).values),
        ) {
            TranslatedValue::handlify(value);
        }
        (*this).handle_state = HandleState::Handles;
    }

    /// Returns the active (potentially debug) BytecodeArray associated with this
    /// frame's SharedFunctionInfo after verifying that the frame's original
    /// BytecodeArray is consistent with it.
    pub unsafe fn get_active_bytecode_array(this: *const Self, isolate: *mut Isolate) -> Tagged<BytecodeArray> {
        let mut bytecodes = SharedFunctionInfo::get_bytecode_arrays(Self::raw_shared_info(this).arrow(), isolate);
        sbxcheck_eq!(
            bytecodes.original().read_unaligned(),
            Self::raw_bytecode_array(this),
            c"bytecodes.original == raw_bytecode_array()"
        );
        bytecodes.active().read_unaligned()
    }
}

impl DeoptimizationLiteralProvider {
    pub unsafe fn construct(this: *mut Self, literal_array: Tagged<DeoptimizationLiteralArray>) {
        (*this).literals_on_heap = literal_array;
        (*this).literals_off_heap = vector::<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>::new();
    }

    pub unsafe fn construct_from_deoptimization_literal(
        this: *mut Self,
        literals: *mut vector<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>,
    ) {
        (*this).literals_on_heap = <Tagged<DeoptimizationLiteralArray>>::new();
        (*this).literals_off_heap =
            vector::<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>::new_move(literals);
    }

    pub unsafe fn destroy(this: *mut Self) {
        vector::<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>::destroy(&raw mut (*this).literals_off_heap);
    }

    pub unsafe fn get(this: *const Self, container: *mut TranslatedState, literal_index: i32) -> TranslatedValue {
        if !(*this).literals_on_heap.base.is_null() {
            return TranslatedValue::new_tagged(
                container,
                DeoptimizationLiteralArray::get((*this).literals_on_heap.arrow(), literal_index),
            );
        }
        check_3!(V8_FLAGS.wasm_deopt, c"v8_flags.wasm_deopt");
        check_lt_4!(
            literal_index,
            vector::<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>::size(
                &raw const (*this).literals_off_heap
            ),
            c"literal_index < literals_off_heap_.size()"
        );
        let literal = vector::<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>::index(
            &raw const (*this).literals_off_heap,
            literal_index as usize,
        );
        match (*literal).kind() {
            DeoptimizationLiteralKind::WasmInt32 => TranslatedValue::new_int32(container, (*literal).get_int32()),
            DeoptimizationLiteralKind::SignedBigInt64 => TranslatedValue::new_int64(container, (*literal).get_int64()),
            DeoptimizationLiteralKind::WasmFloat32 => TranslatedValue::new_float(container, (*literal).get_float32()),
            DeoptimizationLiteralKind::WasmFloat64 => TranslatedValue::new_double(container, (*literal).get_float64()),
            DeoptimizationLiteralKind::WasmI31Ref => {
                TranslatedValue::new_tagged(container, TaggedObject::from_tagged_impl((*literal).get_smi().base))
            }
            _ => unimplemented!(),
        }
    }
}

impl TranslatedState {
    pub unsafe fn create_next_translated_frame(
        ret: *mut TranslatedFrame,
        this: *mut Self,
        iterator: *mut DeoptTranslationIterator,
        protected_literal_array: Tagged<ProtectedFixedArray>,
        literal_array: *const DeoptimizationLiteralProvider,
        fp: usize,
        trace_file: *mut IOFILE,
    ) {
        let opcode = DeoptTranslationIterator::next_opcode(iterator);
        match opcode {
            TranslationOpcode::INTERPRETED_FRAME_WITH_RETURN | TranslationOpcode::INTERPRETED_FRAME_WITHOUT_RETURN => {
                let bytecode_offset = BytecodeOffset::new(DeoptTranslationIterator::next_operand(iterator));
                let shared_info = cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).arrow(),
                        DeoptTranslationIterator::next_operand(iterator),
                    ),
                );
                let bytecode_array =
                    sbx_cast_union::<Smi, TrustedObject, TaggedObject, BytecodeArray, CastTraitsBytecodeArray>(
                        TaggedArrayBaseProtectedFixedArray::get(
                            protected_literal_array.arrow() as *const TaggedArrayBaseProtectedFixedArray,
                            DeoptTranslationIterator::next_operand(iterator) as u32,
                        ),
                    );
                let height = DeoptTranslationIterator::next_operand_unsigned(iterator);
                let mut return_value_offset: i32 = 0;
                let mut return_value_count: i32 = 0;
                if matches!(opcode, TranslationOpcode::INTERPRETED_FRAME_WITH_RETURN) {
                    return_value_offset = DeoptTranslationIterator::next_operand(iterator);
                    return_value_count = DeoptTranslationIterator::next_operand(iterator);
                }
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, name = SharedFunctionInfo::debug_name_c_str(shared_info.arrow()));
                    print_f_io_file(trace_file, c"  reading input frame %s".as_ptr(), rt::va!(name.get()));
                    let arg_count = BytecodeArray::parameter_count(bytecode_array.arrow()) as i32;
                    print_f_io_file(
                        trace_file,
                        c" => bytecode_offset=%d, args=%d, height=%u, retval=%i(#%i); inputs:\n".as_ptr(),
                        rt::va!(bytecode_offset.to_int(), arg_count, height, return_value_offset, return_value_count),
                    );
                }
                TranslatedFrame::unoptimized_js_frame(
                    ret,
                    bytecode_offset,
                    shared_info,
                    bytecode_array,
                    height,
                    return_value_offset,
                    return_value_count,
                );
                return;
            }
            TranslationOpcode::INLINED_EXTRA_ARGUMENTS => {
                let shared_info = cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).arrow(),
                        DeoptTranslationIterator::next_operand(iterator),
                    ),
                );
                let height = DeoptTranslationIterator::next_operand_unsigned(iterator);
                let parameter_count = DeoptTranslationIterator::next_operand_unsigned(iterator);
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, name = SharedFunctionInfo::debug_name_c_str(shared_info.arrow()));
                    print_f_io_file(trace_file, c"  reading inlined arguments frame %s".as_ptr(), rt::va!(name.get()));
                    print_f_io_file(
                        trace_file,
                        c" => height=%u, parameter_count=%u; inputs:\n".as_ptr(),
                        rt::va!(height, parameter_count),
                    );
                }
                TranslatedFrame::inlined_extra_arguments(ret, shared_info, height, parameter_count);
                return;
            }
            TranslationOpcode::CONSTRUCT_CREATE_STUB_FRAME => {
                let shared_info = cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).arrow(),
                        DeoptTranslationIterator::next_operand(iterator),
                    ),
                );
                let height = DeoptTranslationIterator::next_operand_unsigned(iterator);
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, name = SharedFunctionInfo::debug_name_c_str(shared_info.arrow()));
                    print_f_io_file(
                        trace_file,
                        c"  reading construct create stub frame %s => height = %d; inputs:\n".as_ptr(),
                        rt::va!(name.get(), height),
                    );
                }
                TranslatedFrame::construct_create_stub_frame(ret, shared_info, height);
                return;
            }
            TranslationOpcode::CONSTRUCT_INVOKE_STUB_FRAME => {
                let shared_info = cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).arrow(),
                        DeoptTranslationIterator::next_operand(iterator),
                    ),
                );
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, name = SharedFunctionInfo::debug_name_c_str(shared_info.arrow()));
                    print_f_io_file(
                        trace_file,
                        c"  reading construct invoke stub frame %s, inputs:\n".as_ptr(),
                        rt::va!(name.get()),
                    );
                }
                TranslatedFrame::construct_invoke_stub_frame(ret, shared_info);
                return;
            }
            TranslationOpcode::BUILTIN_CONTINUATION_FRAME => {
                let bytecode_offset = BytecodeOffset::new(DeoptTranslationIterator::next_operand(iterator));
                let shared_info = cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).arrow(),
                        DeoptTranslationIterator::next_operand(iterator),
                    ),
                );
                let height = DeoptTranslationIterator::next_operand_unsigned(iterator);
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, name = SharedFunctionInfo::debug_name_c_str(shared_info.arrow()));
                    print_f_io_file(
                        trace_file,
                        c"  reading builtin continuation frame %s".as_ptr(),
                        rt::va!(name.get()),
                    );
                    print_f_io_file(
                        trace_file,
                        c" => bytecode_offset=%d, height=%u; inputs:\n".as_ptr(),
                        rt::va!(bytecode_offset.to_int(), height),
                    );
                }
                TranslatedFrame::builtin_continuation_frame(ret, bytecode_offset, shared_info, height);
                return;
            }
            TranslationOpcode::WASM_INLINED_INTO_JS_FRAME => {
                let bailout_id = BytecodeOffset::new(DeoptTranslationIterator::next_operand(iterator));
                let shared_info = cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).arrow(),
                        DeoptTranslationIterator::next_operand(iterator),
                    ),
                );
                let height = DeoptTranslationIterator::next_operand_unsigned(iterator);
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, name = SharedFunctionInfo::debug_name_c_str(shared_info.arrow()));
                    print_f_io_file(
                        trace_file,
                        c"  reading Wasm inlined into JS frame %s".as_ptr(),
                        rt::va!(name.get()),
                    );
                    print_f_io_file(
                        trace_file,
                        c" => bailout_id=%d, height=%u ; inputs:\n".as_ptr(),
                        rt::va!(bailout_id.to_int(), height),
                    );
                }
                TranslatedFrame::wasm_inlined_into_js_frame(ret, bailout_id, shared_info, height);
                return;
            }
            TranslationOpcode::JS_TO_WASM_BUILTIN_CONTINUATION_FRAME => {
                let bailout_id = BytecodeOffset::new(DeoptTranslationIterator::next_operand(iterator));
                let shared_info = cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).arrow(),
                        DeoptTranslationIterator::next_operand(iterator),
                    ),
                );
                let height = DeoptTranslationIterator::next_operand_unsigned(iterator);
                let return_kind_code = DeoptTranslationIterator::next_operand(iterator);
                let mut return_kind = optional::<ValueKind>::new_value_kind();
                if return_kind_code != NO_WASM_RETURN_KIND {
                    return_kind = optional::<ValueKind>::from_v(ValueKind::from_raw(return_kind_code as u8));
                }
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, name = SharedFunctionInfo::debug_name_c_str(shared_info.arrow()));
                    print_f_io_file(
                        trace_file,
                        c"  reading JS to Wasm builtin continuation frame %s".as_ptr(),
                        rt::va!(name.get()),
                    );
                    print_f_io_file(
                        trace_file,
                        c" => bailout_id=%d, height=%u return_type=%d; inputs:\n".as_ptr(),
                        rt::va!(
                            bailout_id.to_int(),
                            height,
                            if return_kind.base.base.base.base.base.has_value() {
                                *optional::<ValueKind>::value_mut(&raw mut return_kind) as i32
                            } else {
                                -1i32
                            }
                        ),
                    );
                }
                TranslatedFrame::js_to_wasm_builtin_continuation_frame(
                    ret,
                    bailout_id,
                    shared_info,
                    height,
                    return_kind,
                );
                return;
            }
            TranslationOpcode::LIFTOFF_FRAME => {
                let bailout_id = BytecodeOffset::new(DeoptTranslationIterator::next_operand(iterator));
                let height = DeoptTranslationIterator::next_operand_unsigned(iterator);
                let function_id = DeoptTranslationIterator::next_operand_unsigned(iterator);
                if !trace_file.is_null() {
                    print_f_io_file(trace_file, c"  reading input for liftoff frame".as_ptr(), rt::va!());
                    print_f_io_file(
                        trace_file,
                        c" => bailout_id=%d, height=%u, function_id=%u ; inputs:\n".as_ptr(),
                        rt::va!(bailout_id.to_int(), height, function_id),
                    );
                }
                TranslatedFrame::liftoff_frame(ret, bailout_id, height, function_id);
                return;
            }
            TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_FRAME => {
                let bytecode_offset = BytecodeOffset::new(DeoptTranslationIterator::next_operand(iterator));
                let shared_info = cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).arrow(),
                        DeoptTranslationIterator::next_operand(iterator),
                    ),
                );
                let height = DeoptTranslationIterator::next_operand_unsigned(iterator);
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, name = SharedFunctionInfo::debug_name_c_str(shared_info.arrow()));
                    print_f_io_file(
                        trace_file,
                        c"  reading JavaScript builtin continuation frame %s".as_ptr(),
                        rt::va!(name.get()),
                    );
                    print_f_io_file(
                        trace_file,
                        c" => bytecode_offset=%d, height=%u; inputs:\n".as_ptr(),
                        rt::va!(bytecode_offset.to_int(), height),
                    );
                }
                TranslatedFrame::java_script_builtin_continuation_frame(ret, bytecode_offset, shared_info, height);
                return;
            }
            TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME => {
                let bytecode_offset = BytecodeOffset::new(DeoptTranslationIterator::next_operand(iterator));
                let shared_info = cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(
                    DeoptimizationLiteralArray::get(
                        DeoptimizationLiteralProvider::get_on_heap_literals(literal_array).arrow(),
                        DeoptTranslationIterator::next_operand(iterator),
                    ),
                );
                let height = DeoptTranslationIterator::next_operand_unsigned(iterator);
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, name = SharedFunctionInfo::debug_name_c_str(shared_info.arrow()));
                    print_f_io_file(
                        trace_file,
                        c"  reading JavaScript builtin continuation frame with catch %s".as_ptr(),
                        rt::va!(name.get()),
                    );
                    print_f_io_file(
                        trace_file,
                        c" => bytecode_offset=%d, height=%u; inputs:\n".as_ptr(),
                        rt::va!(bytecode_offset.to_int(), height),
                    );
                }
                TranslatedFrame::java_script_builtin_continuation_with_catch_frame(
                    ret,
                    bytecode_offset,
                    shared_info,
                    height,
                );
                return;
            }
            TranslationOpcode::UPDATE_FEEDBACK
            | TranslationOpcode::BEGIN_WITH_FEEDBACK
            | TranslationOpcode::BEGIN_WITHOUT_FEEDBACK
            | TranslationOpcode::DUPLICATED_OBJECT
            | TranslationOpcode::ARGUMENTS_ELEMENTS
            | TranslationOpcode::ARGUMENTS_LENGTH
            | TranslationOpcode::REST_LENGTH
            | TranslationOpcode::CAPTURED_OBJECT
            | TranslationOpcode::STRING_CONCAT
            | TranslationOpcode::REGISTER
            | TranslationOpcode::INT32_REGISTER
            | TranslationOpcode::INT64_REGISTER
            | TranslationOpcode::SIGNED_BIGINT64_REGISTER
            | TranslationOpcode::UNSIGNED_BIGINT64_REGISTER
            | TranslationOpcode::UINT32_REGISTER
            | TranslationOpcode::BOOL_REGISTER
            | TranslationOpcode::FLOAT_REGISTER
            | TranslationOpcode::DOUBLE_REGISTER
            | TranslationOpcode::HOLEY_DOUBLE_REGISTER
            | TranslationOpcode::SIMD128_REGISTER
            | TranslationOpcode::TAGGED_STACK_SLOT
            | TranslationOpcode::INT32_STACK_SLOT
            | TranslationOpcode::INT64_STACK_SLOT
            | TranslationOpcode::SIGNED_BIGINT64_STACK_SLOT
            | TranslationOpcode::UNSIGNED_BIGINT64_STACK_SLOT
            | TranslationOpcode::UINT32_STACK_SLOT
            | TranslationOpcode::BOOL_STACK_SLOT
            | TranslationOpcode::FLOAT_STACK_SLOT
            | TranslationOpcode::DOUBLE_STACK_SLOT
            | TranslationOpcode::SIMD128_STACK_SLOT
            | TranslationOpcode::HOLEY_DOUBLE_STACK_SLOT
            | TranslationOpcode::LITERAL
            | TranslationOpcode::DOUBLE_LITERAL
            | TranslationOpcode::HOLEY_DOUBLE_LITERAL
            | TranslationOpcode::OPTIMIZED_OUT
            | TranslationOpcode::MATCH_PREVIOUS_TRANSLATION => {}
        }
        unreachable!()
    }
}

impl TranslatedFrame {
    pub unsafe fn advance_iterator(iter: *mut *mut TranslatedValue) {
        let mut values_to_skip: i32 = 1;
        while values_to_skip > 0 {
            // Consume the current element.
            values_to_skip -= 1;
            // Add all the children.
            values_to_skip = values_to_skip.wrapping_add(TranslatedValue::get_children_count(*iter));
            *iter = (*iter).add(1);
        }
    }
}

impl TranslatedState {
    /// Creates translated values for an arguments backing store, or the backing
    /// store for rest parameters depending on the given {type}. The TranslatedValue
    /// objects for the fields are not read from the
    /// DeoptimizationFrameTranslation::Iterator, but instead created on-the-fly
    /// based on dynamic information in the optimized frame.
    pub unsafe fn create_arguments_elements_translated_values(
        this: *mut Self,
        frame_index: i32,
        input_frame_pointer: usize,
        type_: CreateArgumentsType,
        trace_file: *mut IOFILE,
    ) {
        let frame = <SmallVector<TranslatedFrame, 3>>::index_mut(&raw mut (*this).frames, frame_index as usize);
        let length: u32 = if matches!(type_, CreateArgumentsType::RestParameter) {
            if (*this).actual_argument_count > (*this).formal_parameter_count {
                (*this).actual_argument_count.wrapping_sub((*this).formal_parameter_count)
            } else {
                0
            }
        } else {
            (*this).actual_argument_count
        };
        let object_index =
            vector::<ObjectPosition, allocator<ObjectPosition>>::size(&raw const (*this).object_positions) as i32;
        let value_index = <SmallVector<TranslatedValue, 8>>::size(&raw const (*frame).values) as i32;
        if !trace_file.is_null() {
            print_f_io_file(
                trace_file,
                c"arguments elements object #%d (type = %d, length = %d)".as_ptr(),
                rt::va!(object_index, type_ as i32, length),
            );
        }
        vector::<ObjectPosition, allocator<ObjectPosition>>::push_back_move(
            &raw mut (*this).object_positions,
            ObjectPosition { frame_index, value_index },
        );
        TranslatedFrame::add(
            frame,
            &TranslatedValue::new_deferred_object(
                this,
                (length as i32).wrapping_add(FixedArray::offset_of_data_start_fixed_array() / TAGGED_SIZE),
                object_index,
            ),
        );
        let roots = ReadOnlyRoots::from_isolate((*this).isolate);
        TranslatedFrame::add(
            frame,
            &TranslatedValue::new_tagged(this, TaggedObject::from_tagged_impl(roots.fixed_array_map().base.base.base)),
        );
        TranslatedFrame::add(frame, &TranslatedValue::new_uint32(this, length));
        let mut number_of_holes: u32 = 0;
        if matches!(type_, CreateArgumentsType::MappedArguments) {
            // If the actual number of arguments is less than the number of formal
            // parameters, we have fewer holes to fill to not overshoot the length.
            number_of_holes = (*this).formal_parameter_count.min(length);
        }
        for _ in 0..number_of_holes {
            TranslatedFrame::add(
                frame,
                &TranslatedValue::new_tagged(
                    this,
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                ),
            );
        }
        let argc = length.wrapping_sub(number_of_holes);
        let mut start_index = number_of_holes;
        if matches!(type_, CreateArgumentsType::RestParameter) {
            start_index = (*this).formal_parameter_count;
        }
        for i in 0..argc {
            // Skip the receiver.
            let offset = i.wrapping_add(start_index).wrapping_add(1);
            let arguments_frame: usize =
                if offset > (*this).formal_parameter_count { (*this).stack_frame_pointer } else { input_frame_pointer };
            let argument_slot = arguments_frame
                .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                .wrapping_add(offset.wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize);
            TranslatedFrame::add(
                frame,
                &TranslatedValue::new_tagged(this, FullObjectSlot::with_ptr(argument_slot).deref()),
            );
        }
    }

    /// We can't intermix stack decoding and allocations because the deoptimization
    /// infrastructure is not GC safe.
    /// Thus we build a temporary structure in malloced space.
    /// The TranslatedValue objects created correspond to the static translation
    /// instructions from the DeoptTranslationIterator, except for
    /// TranslationOpcode::ARGUMENTS_ELEMENTS, where the number and values of the
    /// FixedArray elements depend on dynamic information from the optimized frame.
    /// Returns the number of expected nested translations from the
    /// DeoptTranslationIterator.
    pub unsafe fn create_next_translated_value_no_is_tracing(
        this: *mut Self,
        frame_index: i32,
        iterator: *mut DeoptTranslationIterator,
        literal_array: *const DeoptimizationLiteralProvider,
        fp: usize,
        registers: *mut RegisterValues,
        trace_file: *mut IOFILE,
    ) -> i32 {
        rt::local!(converter = NameConverter::construct());
        let frame = <SmallVector<TranslatedFrame, 3>>::index_mut(&raw mut (*this).frames, frame_index as usize);
        let value_index = <SmallVector<TranslatedValue, 8>>::size(&raw const (*frame).values) as i32;
        let opcode = DeoptTranslationIterator::next_opcode(iterator);
        match opcode {
            TranslationOpcode::BEGIN_WITH_FEEDBACK
            | TranslationOpcode::BEGIN_WITHOUT_FEEDBACK
            | TranslationOpcode::INTERPRETED_FRAME_WITH_RETURN
            | TranslationOpcode::INTERPRETED_FRAME_WITHOUT_RETURN
            | TranslationOpcode::INLINED_EXTRA_ARGUMENTS
            | TranslationOpcode::CONSTRUCT_CREATE_STUB_FRAME
            | TranslationOpcode::CONSTRUCT_INVOKE_STUB_FRAME
            | TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_FRAME
            | TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME
            | TranslationOpcode::BUILTIN_CONTINUATION_FRAME
            | TranslationOpcode::WASM_INLINED_INTO_JS_FRAME
            | TranslationOpcode::JS_TO_WASM_BUILTIN_CONTINUATION_FRAME
            | TranslationOpcode::LIFTOFF_FRAME
            | TranslationOpcode::UPDATE_FEEDBACK
            | TranslationOpcode::MATCH_PREVIOUS_TRANSLATION => {
                // Peeled off before getting here.
            }
            TranslationOpcode::DUPLICATED_OBJECT => {
                let object_id = DeoptTranslationIterator::next_operand(iterator);
                vector::<ObjectPosition, allocator<ObjectPosition>>::push_back_copy(
                    &raw mut (*this).object_positions,
                    *vector::<ObjectPosition, allocator<ObjectPosition>>::index_mut(
                        &raw mut (*this).object_positions,
                        object_id as usize,
                    ),
                );
                let translated_value = TranslatedValue::new_duplicate_object(this, object_id);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::ARGUMENTS_ELEMENTS => {
                let arguments_type =
                    CreateArgumentsType::from_raw(DeoptTranslationIterator::next_operand(iterator) as u8);
                Self::create_arguments_elements_translated_values(this, frame_index, fp, arguments_type, trace_file);
                return 0;
            }
            TranslationOpcode::ARGUMENTS_LENGTH => {
                TranslatedFrame::add(frame, &TranslatedValue::new_uint32(this, (*this).actual_argument_count));
                return 0;
            }
            TranslationOpcode::REST_LENGTH => {
                let rest_length: u32 = if (*this).actual_argument_count > (*this).formal_parameter_count {
                    (*this).actual_argument_count.wrapping_sub((*this).formal_parameter_count)
                } else {
                    0
                };
                TranslatedFrame::add(frame, &TranslatedValue::new_uint32(this, rest_length));
                return 0;
            }
            TranslationOpcode::CAPTURED_OBJECT => {
                let field_count = DeoptTranslationIterator::next_operand(iterator);
                let object_index =
                    vector::<ObjectPosition, allocator<ObjectPosition>>::size(&raw const (*this).object_positions)
                        as i32;
                vector::<ObjectPosition, allocator<ObjectPosition>>::push_back_move(
                    &raw mut (*this).object_positions,
                    ObjectPosition { frame_index, value_index },
                );
                let translated_value = TranslatedValue::new_deferred_object(this, field_count, object_index);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::STRING_CONCAT => {
                let object_index =
                    vector::<ObjectPosition, allocator<ObjectPosition>>::size(&raw const (*this).object_positions)
                        as i32;
                vector::<ObjectPosition, allocator<ObjectPosition>>::push_back_move(
                    &raw mut (*this).object_positions,
                    ObjectPosition { frame_index, value_index },
                );
                let translated_value = TranslatedValue::new_string_concat(this, object_index);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_register(registers, input_reg as u32);
                let uncompressed_value = Self::decompress_if_needed(value);
                let translated_value = TranslatedValue::new_tagged(this, TaggedObject::with_o(uncompressed_value));
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::INT32_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_register(registers, input_reg as u32);
                let translated_value = TranslatedValue::new_int32(this, value as i32);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::INT64_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_register(registers, input_reg as u32);
                let translated_value = TranslatedValue::new_int64(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::SIGNED_BIGINT64_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_register(registers, input_reg as u32);
                let translated_value = TranslatedValue::new_int64_to_bigint(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::UNSIGNED_BIGINT64_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_register(registers, input_reg as u32);
                let translated_value = TranslatedValue::new_uint64_to_bigint(this, value as usize);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::UINT32_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_register(registers, input_reg as u32);
                let translated_value = TranslatedValue::new_uint32(this, value as u32);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::BOOL_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_register(registers, input_reg as u32);
                let translated_value = TranslatedValue::new_bool(this, value as u32);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::FLOAT_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_float_register(registers, input_reg as u32);
                let translated_value = TranslatedValue::new_float(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::DOUBLE_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_double_register(registers, input_reg as u32);
                let translated_value = TranslatedValue::new_double(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::HOLEY_DOUBLE_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_double_register(registers, input_reg as u32);
                let translated_value = TranslatedValue::new_holey_double(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::SIMD128_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_simd128_register(registers, input_reg as u32);
                let translated_value = TranslatedValue::new_simd128(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::TAGGED_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = *(fp.wrapping_add(slot_offset as usize) as *mut isize);
                let uncompressed_value = Self::decompress_if_needed(value);
                let translated_value = TranslatedValue::new_tagged(this, TaggedObject::with_o(uncompressed_value));
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::INT32_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_uint32_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_int32(this, value as i32);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::INT64_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_uint64_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_int64(this, value as isize);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::SIGNED_BIGINT64_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_uint64_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_int64_to_bigint(this, value as isize);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::UNSIGNED_BIGINT64_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_uint64_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_uint64_to_bigint(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::UINT32_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_uint32_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_uint32(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::BOOL_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_uint32_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_bool(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::FLOAT_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_float_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_float(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::DOUBLE_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_double_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_double(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::SIMD128_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_simd128_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_simd128(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::HOLEY_DOUBLE_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_double_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_holey_double(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::DOUBLE_LITERAL => {
                let low = DeoptTranslationIterator::next_operand_unsigned(iterator);
                let high = DeoptTranslationIterator::next_operand_unsigned(iterator);
                let value = Float64::from_bits(((high as usize) << 32) | low as usize);
                let translated_value = TranslatedValue::new_double(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::HOLEY_DOUBLE_LITERAL => {
                let low = DeoptTranslationIterator::next_operand_unsigned(iterator);
                let high = DeoptTranslationIterator::next_operand_unsigned(iterator);
                let value = Float64::from_bits(((high as usize) << 32) | low as usize);
                let translated_value = TranslatedValue::new_holey_double(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::LITERAL => {
                let literal_index = DeoptTranslationIterator::next_operand(iterator);
                let translated_value = DeoptimizationLiteralProvider::get(literal_array, this, literal_index);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::OPTIMIZED_OUT => {
                let translated_value = TranslatedValue::new_tagged(
                    this,
                    TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate((*this).isolate).optimized_out().base.base.base,
                    ),
                );
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
        }
        fatal!(c"We should never get here - unexpected deopt info.")
    }

    pub unsafe fn create_next_translated_value_is_tracing(
        this: *mut Self,
        frame_index: i32,
        iterator: *mut DeoptTranslationIterator,
        literal_array: *const DeoptimizationLiteralProvider,
        fp: usize,
        registers: *mut RegisterValues,
        trace_file: *mut IOFILE,
    ) -> i32 {
        rt::local!(converter = NameConverter::construct());
        let frame = <SmallVector<TranslatedFrame, 3>>::index_mut(&raw mut (*this).frames, frame_index as usize);
        let value_index = <SmallVector<TranslatedValue, 8>>::size(&raw const (*frame).values) as i32;
        let opcode = DeoptTranslationIterator::next_opcode(iterator);
        match opcode {
            TranslationOpcode::BEGIN_WITH_FEEDBACK
            | TranslationOpcode::BEGIN_WITHOUT_FEEDBACK
            | TranslationOpcode::INTERPRETED_FRAME_WITH_RETURN
            | TranslationOpcode::INTERPRETED_FRAME_WITHOUT_RETURN
            | TranslationOpcode::INLINED_EXTRA_ARGUMENTS
            | TranslationOpcode::CONSTRUCT_CREATE_STUB_FRAME
            | TranslationOpcode::CONSTRUCT_INVOKE_STUB_FRAME
            | TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_FRAME
            | TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME
            | TranslationOpcode::BUILTIN_CONTINUATION_FRAME
            | TranslationOpcode::WASM_INLINED_INTO_JS_FRAME
            | TranslationOpcode::JS_TO_WASM_BUILTIN_CONTINUATION_FRAME
            | TranslationOpcode::LIFTOFF_FRAME
            | TranslationOpcode::UPDATE_FEEDBACK
            | TranslationOpcode::MATCH_PREVIOUS_TRANSLATION => {
                // Peeled off before getting here.
            }
            TranslationOpcode::DUPLICATED_OBJECT => {
                let object_id = DeoptTranslationIterator::next_operand(iterator);
                print_f_io_file(trace_file, c"duplicated object #%d".as_ptr(), rt::va!(object_id));
                vector::<ObjectPosition, allocator<ObjectPosition>>::push_back_copy(
                    &raw mut (*this).object_positions,
                    *vector::<ObjectPosition, allocator<ObjectPosition>>::index_mut(
                        &raw mut (*this).object_positions,
                        object_id as usize,
                    ),
                );
                let translated_value = TranslatedValue::new_duplicate_object(this, object_id);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::ARGUMENTS_ELEMENTS => {
                let arguments_type =
                    CreateArgumentsType::from_raw(DeoptTranslationIterator::next_operand(iterator) as u8);
                Self::create_arguments_elements_translated_values(this, frame_index, fp, arguments_type, trace_file);
                return 0;
            }
            TranslationOpcode::ARGUMENTS_LENGTH => {
                print_f_io_file(
                    trace_file,
                    c"arguments length field (length = %d)".as_ptr(),
                    rt::va!((*this).actual_argument_count),
                );
                TranslatedFrame::add(frame, &TranslatedValue::new_uint32(this, (*this).actual_argument_count));
                return 0;
            }
            TranslationOpcode::REST_LENGTH => {
                let rest_length: u32 = if (*this).actual_argument_count > (*this).formal_parameter_count {
                    (*this).actual_argument_count.wrapping_sub((*this).formal_parameter_count)
                } else {
                    0
                };
                print_f_io_file(trace_file, c"rest length field (length = %d)".as_ptr(), rt::va!(rest_length));
                TranslatedFrame::add(frame, &TranslatedValue::new_uint32(this, rest_length));
                return 0;
            }
            TranslationOpcode::CAPTURED_OBJECT => {
                let field_count = DeoptTranslationIterator::next_operand(iterator);
                let object_index =
                    vector::<ObjectPosition, allocator<ObjectPosition>>::size(&raw const (*this).object_positions)
                        as i32;
                print_f_io_file(
                    trace_file,
                    c"captured object #%d (length = %d)".as_ptr(),
                    rt::va!(object_index, field_count),
                );
                vector::<ObjectPosition, allocator<ObjectPosition>>::push_back_move(
                    &raw mut (*this).object_positions,
                    ObjectPosition { frame_index, value_index },
                );
                let translated_value = TranslatedValue::new_deferred_object(this, field_count, object_index);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::STRING_CONCAT => {
                let object_index =
                    vector::<ObjectPosition, allocator<ObjectPosition>>::size(&raw const (*this).object_positions)
                        as i32;
                print_f_io_file(trace_file, c"string concatenation #%d".as_ptr(), rt::va!(object_index));
                vector::<ObjectPosition, allocator<ObjectPosition>>::push_back_move(
                    &raw mut (*this).object_positions,
                    ObjectPosition { frame_index, value_index },
                );
                let translated_value = TranslatedValue::new_string_concat(this, object_index);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_register(registers, input_reg as u32);
                let uncompressed_value = Self::decompress_if_needed(value);
                print_f_io_file(
                    trace_file,
                    c"0x%012lx ; %s ".as_ptr(),
                    rt::va!(uncompressed_value, NameConverter::name_of_cpu_register(converter, input_reg)),
                );
                short_print(TaggedObject::with_o(uncompressed_value), trace_file);
                let translated_value = TranslatedValue::new_tagged(this, TaggedObject::with_o(uncompressed_value));
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::INT32_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_register(registers, input_reg as u32);
                print_f_io_file(
                    trace_file,
                    c"%ld ; %s (int32)".as_ptr(),
                    rt::va!(value, NameConverter::name_of_cpu_register(converter, input_reg)),
                );
                let translated_value = TranslatedValue::new_int32(this, value as i32);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::INT64_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_register(registers, input_reg as u32);
                print_f_io_file(
                    trace_file,
                    c"%ld ; %s (int64)".as_ptr(),
                    rt::va!(value, NameConverter::name_of_cpu_register(converter, input_reg)),
                );
                let translated_value = TranslatedValue::new_int64(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::SIGNED_BIGINT64_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_register(registers, input_reg as u32);
                print_f_io_file(
                    trace_file,
                    c"%ld ; %s (signed bigint64)".as_ptr(),
                    rt::va!(value, NameConverter::name_of_cpu_register(converter, input_reg)),
                );
                let translated_value = TranslatedValue::new_int64_to_bigint(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::UNSIGNED_BIGINT64_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_register(registers, input_reg as u32);
                print_f_io_file(
                    trace_file,
                    c"%ld ; %s (unsigned bigint64)".as_ptr(),
                    rt::va!(value, NameConverter::name_of_cpu_register(converter, input_reg)),
                );
                let translated_value = TranslatedValue::new_uint64_to_bigint(this, value as usize);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::UINT32_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_register(registers, input_reg as u32);
                print_f_io_file(
                    trace_file,
                    c"%lu ; %s (uint32)".as_ptr(),
                    rt::va!(value, NameConverter::name_of_cpu_register(converter, input_reg)),
                );
                let translated_value = TranslatedValue::new_uint32(this, value as u32);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::BOOL_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_register(registers, input_reg as u32);
                print_f_io_file(
                    trace_file,
                    c"%ld ; %s (bool)".as_ptr(),
                    rt::va!(value, NameConverter::name_of_cpu_register(converter, input_reg)),
                );
                let translated_value = TranslatedValue::new_bool(this, value as u32);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::FLOAT_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_float_register(registers, input_reg as u32);
                print_f_io_file(
                    trace_file,
                    c"%e ; %s (float)".as_ptr(),
                    rt::va!(
                        Float32::get_scalar(&raw const value) as f64,
                        register_name_xmm_register(RegisterBase::<XMMRegister>::from_code(input_reg as i8))
                    ),
                );
                let translated_value = TranslatedValue::new_float(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::DOUBLE_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_double_register(registers, input_reg as u32);
                print_f_io_file(
                    trace_file,
                    c"%e ; %s (double)".as_ptr(),
                    rt::va!(
                        Float64::get_scalar(&raw const value),
                        register_name_xmm_register(RegisterBase::<XMMRegister>::from_code(input_reg as i8))
                    ),
                );
                let translated_value = TranslatedValue::new_double(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::HOLEY_DOUBLE_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_double_register(registers, input_reg as u32);
                if value.is_hole_nan() {
                    print_f_io_file(trace_file, c"the hole".as_ptr(), rt::va!());
                } else {
                    print_f_io_file(trace_file, c"%e".as_ptr(), rt::va!(Float64::get_scalar(&raw const value)));
                }
                print_f_io_file(
                    trace_file,
                    c" ; %s (holey double)".as_ptr(),
                    rt::va!(register_name_xmm_register(RegisterBase::<XMMRegister>::from_code(input_reg as i8))),
                );
                let translated_value = TranslatedValue::new_holey_double(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::SIMD128_REGISTER => {
                let input_reg = DeoptTranslationIterator::next_operand_unsigned(iterator) as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(this);
                    TranslatedFrame::add(frame, &raw const translated_value);
                    return TranslatedValue::get_children_count(&raw const translated_value);
                }
                let value = RegisterValues::get_simd128_register(registers, input_reg as u32);
                let mut val = Simd128::to_i8x16(&raw const value);
                print_f_io_file(
                    trace_file,
                    c"%02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x ; %s (Simd128)"
                        .as_ptr(),
                    rt::va!(
                        *array::<i8, 16>::index_mut(&raw mut val, 0) as i32,
                        *array::<i8, 16>::index_mut(&raw mut val, 1) as i32,
                        *array::<i8, 16>::index_mut(&raw mut val, 2) as i32,
                        *array::<i8, 16>::index_mut(&raw mut val, 3) as i32,
                        *array::<i8, 16>::index_mut(&raw mut val, 4) as i32,
                        *array::<i8, 16>::index_mut(&raw mut val, 5) as i32,
                        *array::<i8, 16>::index_mut(&raw mut val, 6) as i32,
                        *array::<i8, 16>::index_mut(&raw mut val, 7) as i32,
                        *array::<i8, 16>::index_mut(&raw mut val, 8) as i32,
                        *array::<i8, 16>::index_mut(&raw mut val, 9) as i32,
                        *array::<i8, 16>::index_mut(&raw mut val, 10) as i32,
                        *array::<i8, 16>::index_mut(&raw mut val, 11) as i32,
                        *array::<i8, 16>::index_mut(&raw mut val, 12) as i32,
                        *array::<i8, 16>::index_mut(&raw mut val, 13) as i32,
                        *array::<i8, 16>::index_mut(&raw mut val, 14) as i32,
                        *array::<i8, 16>::index_mut(&raw mut val, 15) as i32,
                        register_name_xmm_register(RegisterBase::<XMMRegister>::from_code(input_reg as i8))
                    ),
                );
                let translated_value = TranslatedValue::new_simd128(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::TAGGED_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = *(fp.wrapping_add(slot_offset as usize) as *mut isize);
                let uncompressed_value = Self::decompress_if_needed(value);
                print_f_io_file(
                    trace_file,
                    c"0x%012lx ;  [fp %c %3d]  ".as_ptr(),
                    rt::va!(
                        uncompressed_value,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                short_print(TaggedObject::with_o(uncompressed_value), trace_file);
                let translated_value = TranslatedValue::new_tagged(this, TaggedObject::with_o(uncompressed_value));
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::INT32_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_uint32_slot(fp, slot_offset);
                print_f_io_file(
                    trace_file,
                    c"%d ; (int32) [fp %c %3d] ".as_ptr(),
                    rt::va!(
                        value as i32,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::new_int32(this, value as i32);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::INT64_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_uint64_slot(fp, slot_offset);
                print_f_io_file(
                    trace_file,
                    c"%ld ; (int64) [fp %c %3d] ".as_ptr(),
                    rt::va!(
                        value as isize,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::new_int64(this, value as isize);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::SIGNED_BIGINT64_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_uint64_slot(fp, slot_offset);
                print_f_io_file(
                    trace_file,
                    c"%ld ; (signed bigint64) [fp %c %3d] ".as_ptr(),
                    rt::va!(
                        value as isize,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::new_int64_to_bigint(this, value as isize);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::UNSIGNED_BIGINT64_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_uint64_slot(fp, slot_offset);
                print_f_io_file(
                    trace_file,
                    c"%ld ; (unsigned bigint64) [fp %c %3d] ".as_ptr(),
                    rt::va!(
                        value as isize,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::new_uint64_to_bigint(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::UINT32_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_uint32_slot(fp, slot_offset);
                print_f_io_file(
                    trace_file,
                    c"%u ; (uint32) [fp %c %3d] ".as_ptr(),
                    rt::va!(
                        value,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::new_uint32(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::BOOL_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_uint32_slot(fp, slot_offset);
                print_f_io_file(
                    trace_file,
                    c"%u ; (bool) [fp %c %3d] ".as_ptr(),
                    rt::va!(
                        value,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::new_bool(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::FLOAT_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_float_slot(fp, slot_offset);
                print_f_io_file(
                    trace_file,
                    c"%e ; (float) [fp %c %3d] ".as_ptr(),
                    rt::va!(
                        Float32::get_scalar(&raw const value) as f64,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::new_float(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::DOUBLE_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_double_slot(fp, slot_offset);
                print_f_io_file(
                    trace_file,
                    c"%e ; (double) [fp %c %d] ".as_ptr(),
                    rt::va!(
                        Float64::get_scalar(&raw const value),
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::new_double(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::SIMD128_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_simd128_slot(fp, slot_offset);
                let mut val = Simd128::to_i8x16(&raw const value);
                print_f_io_file(trace_file, c"%02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x ; (Simd128) [fp %c %d]".as_ptr(), rt::va!(*array::<i8, 16>::index_mut(&raw mut val, 0) as i32, *array::<i8, 16>::index_mut(&raw mut val, 1) as i32, *array::<i8, 16>::index_mut(&raw mut val, 2) as i32, *array::<i8, 16>::index_mut(&raw mut val, 3) as i32, *array::<i8, 16>::index_mut(&raw mut val, 4) as i32, *array::<i8, 16>::index_mut(&raw mut val, 5) as i32, *array::<i8, 16>::index_mut(&raw mut val, 6) as i32, *array::<i8, 16>::index_mut(&raw mut val, 7) as i32, *array::<i8, 16>::index_mut(&raw mut val, 8) as i32, *array::<i8, 16>::index_mut(&raw mut val, 9) as i32, *array::<i8, 16>::index_mut(&raw mut val, 10) as i32, *array::<i8, 16>::index_mut(&raw mut val, 11) as i32, *array::<i8, 16>::index_mut(&raw mut val, 12) as i32, *array::<i8, 16>::index_mut(&raw mut val, 13) as i32, *array::<i8, 16>::index_mut(&raw mut val, 14) as i32, *array::<i8, 16>::index_mut(&raw mut val, 15) as i32, if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32, slot_offset.wrapping_abs()));
                let translated_value = TranslatedValue::new_simd128(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::HOLEY_DOUBLE_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(
                    DeoptTranslationIterator::next_operand(iterator),
                );
                let value = Self::get_double_slot(fp, slot_offset);
                if value.is_hole_nan() {
                    print_f_io_file(trace_file, c"the hole".as_ptr(), rt::va!());
                } else {
                    print_f_io_file(trace_file, c"%e".as_ptr(), rt::va!(Float64::get_scalar(&raw const value)));
                }
                print_f_io_file(
                    trace_file,
                    c" ; (holey double) [fp %c %d] ".as_ptr(),
                    rt::va!(if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32, slot_offset.wrapping_abs()),
                );
                let translated_value = TranslatedValue::new_holey_double(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::DOUBLE_LITERAL => {
                let low = DeoptTranslationIterator::next_operand_unsigned(iterator);
                let high = DeoptTranslationIterator::next_operand_unsigned(iterator);
                let value = Float64::from_bits(((high as usize) << 32) | low as usize);
                if Float64::is_nan(&raw const value) {
                    print_f_io_file(
                        trace_file,
                        c"(double literal %e 0x%lx)".as_ptr(),
                        rt::va!(Float64::get_scalar(&raw const value), value.get_bits()),
                    );
                } else {
                    print_f_io_file(
                        trace_file,
                        c"(double literal %e)".as_ptr(),
                        rt::va!(Float64::get_scalar(&raw const value)),
                    );
                }
                let translated_value = TranslatedValue::new_double(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::HOLEY_DOUBLE_LITERAL => {
                let low = DeoptTranslationIterator::next_operand_unsigned(iterator);
                let high = DeoptTranslationIterator::next_operand_unsigned(iterator);
                let value = Float64::from_bits(((high as usize) << 32) | low as usize);
                if value.is_hole_nan() {
                    print_f_io_file(trace_file, c"(holey double literal hole nan)".as_ptr(), rt::va!());
                } else if value.is_undefined_nan() {
                    print_f_io_file(trace_file, c"(holey double literal undefined nan)".as_ptr(), rt::va!());
                } else if Float64::is_nan(&raw const value) {
                    print_f_io_file(
                        trace_file,
                        c"(holey double literal %e 0x%lx)".as_ptr(),
                        rt::va!(Float64::get_scalar(&raw const value), value.get_bits()),
                    );
                } else {
                    print_f_io_file(
                        trace_file,
                        c"(holey double literal %e)".as_ptr(),
                        rt::va!(Float64::get_scalar(&raw const value)),
                    );
                }
                let translated_value = TranslatedValue::new_holey_double(this, value);
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::LITERAL => {
                let literal_index = DeoptTranslationIterator::next_operand(iterator);
                let translated_value = DeoptimizationLiteralProvider::get(literal_array, this, literal_index);
                if matches!(TranslatedValue::kind(&raw const translated_value), TranslatedValueKind::Tagged) {
                    print_f_io_file(
                        trace_file,
                        c"0x%012lx ; (literal %2d) ".as_ptr(),
                        rt::va!(TranslatedValue::raw_literal(&raw const translated_value).base.ptr(), literal_index),
                    );
                    short_print(TranslatedValue::raw_literal(&raw const translated_value), trace_file);
                } else {
                    match TranslatedValue::kind(&raw const translated_value) {
                        TranslatedValueKind::Double => {
                            if Float64::is_nan(&TranslatedValue::double_value(&raw const translated_value)) {
                                print_f_io_file(
                                    trace_file,
                                    c"(wasm double literal %f 0x%lx)".as_ptr(),
                                    rt::va!(
                                        Float64::get_scalar(&TranslatedValue::double_value(
                                            &raw const translated_value
                                        )),
                                        TranslatedValue::double_value(&raw const translated_value).get_bits()
                                    ),
                                );
                            } else {
                                print_f_io_file(
                                    trace_file,
                                    c"(wasm double literal %f)".as_ptr(),
                                    rt::va!(Float64::get_scalar(&TranslatedValue::double_value(
                                        &raw const translated_value
                                    ))),
                                );
                            }
                        }
                        TranslatedValueKind::Float => {
                            if Float32::is_nan(&TranslatedValue::float_value(&raw const translated_value)) {
                                print_f_io_file(
                                    trace_file,
                                    c"(wasm float literal %f 0x%x)".as_ptr(),
                                    rt::va!(
                                        Float32::get_scalar(&TranslatedValue::float_value(&raw const translated_value))
                                            as f64,
                                        TranslatedValue::float_value(&raw const translated_value).get_bits()
                                    ),
                                );
                            } else {
                                print_f_io_file(
                                    trace_file,
                                    c"(wasm float literal %f)".as_ptr(),
                                    rt::va!(Float32::get_scalar(&TranslatedValue::float_value(
                                        &raw const translated_value
                                    )) as f64),
                                );
                            }
                        }
                        TranslatedValueKind::Int64 => {
                            print_f_io_file(
                                trace_file,
                                c"(wasm int64 literal %ld)".as_ptr(),
                                rt::va!(TranslatedValue::int64_value(&raw const translated_value)),
                            );
                        }
                        TranslatedValueKind::Int32 => {
                            print_f_io_file(
                                trace_file,
                                c"(wasm int32 literal %d)".as_ptr(),
                                rt::va!(TranslatedValue::int32_value(&raw const translated_value)),
                            );
                        }
                        _ => {
                            print_f_io_file(trace_file, c" (wasm literal) ".as_ptr(), rt::va!());
                        }
                    }
                }
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
            TranslationOpcode::OPTIMIZED_OUT => {
                print_f_io_file(trace_file, c"(optimized out)".as_ptr(), rt::va!());
                let translated_value = TranslatedValue::new_tagged(
                    this,
                    TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate((*this).isolate).optimized_out().base.base.base,
                    ),
                );
                TranslatedFrame::add(frame, &raw const translated_value);
                return TranslatedValue::get_children_count(&raw const translated_value);
            }
        }
        fatal!(c"We should never get here - unexpected deopt info.")
    }

    pub unsafe fn decompress_if_needed(value: isize) -> usize {
        // The 32-bit compressed values are supposed to be sign-extended on
        // loongarch64.
        // Retain the validation logic to handle potentially zero-extended
        // compressed values.
        if value as usize <= u32::MAX as usize {
            V8HeapCompressionScheme::decompress_tagged(value as u32)
        } else {
            value as usize
        }
    }

    /// Resolves one deopt translation value opcode to a raw Tagged<Object>,
    /// reading from the live frame if needed.  Only LITERAL and
    /// TAGGED_STACK_SLOT can be resolved cheaply; for any other opcode the
    /// iterator is left positioned just past the opcode and std::nullopt is
    /// returned so the caller can fall back to the full materialization path.
    pub unsafe fn try_resolve_tagged_value(
        it: *mut DeoptTranslationIterator,
        fp: usize,
        literals: Tagged<DeoptimizationLiteralArray>,
    ) -> optional<TaggedObject> {
        let opcode = DeoptTranslationIterator::next_opcode(it);
        match opcode {
            TranslationOpcode::LITERAL => {
                let literal_index = DeoptTranslationIterator::next_operand(it);
                optional::<TaggedObject>::from_v(DeoptimizationLiteralArray::get(literals.arrow(), literal_index))
            }
            TranslationOpcode::TAGGED_STACK_SLOT => {
                let slot_offset =
                    OptimizedJSFrame::stack_slot_offset_relative_to_fp(DeoptTranslationIterator::next_operand(it));
                let value = *(fp.wrapping_add(slot_offset as usize) as *mut isize);
                optional::<TaggedObject>::from_v(TaggedObject::with_o(Self::decompress_if_needed(value)))
            }
            _ => {
                // Any other encoding (unboxed numerics, register-resident values,
                // captured objects, etc.) requires the full TranslatedState path to
                // materialize. Caller should fall back.
                DeoptTranslationIterator::skip_operands(it, translation_opcode_operand_count(opcode));
                optional::<TaggedObject>::from_nullopt_t(NULLOPT)
            }
        }
    }

    /// This constructor is for the purpose of merely inspecting an optimized
    /// frame. It is used by stack trace generation and various debugging features.
    pub unsafe fn construct_with_frame(this: *mut Self, frame: *const JavaScriptFrame) {
        (*this).purpose = TranslatedStatePurpose::FrameInspection;
        <SmallVector<TranslatedFrame, 3>>::construct::<{ INLINE_SIZE_3 }>(&raw mut (*this).frames);
        (*this).isolate = std::ptr::null_mut::<Isolate>();
        (*this).stack_frame_pointer = NULL_ADDRESS;
        (*this).object_positions = vector::<ObjectPosition, allocator<ObjectPosition>>::new();
        (*this).feedback_vector_handle = Handle::<FeedbackVector>::new();
        (*this).feedback_vector = <Tagged<FeedbackVector>>::new();
        (*this).feedback_slot = FeedbackSlot::new();
        let mut deopt_index = SafepointEntryBase::NO_DEOPT_INDEX;
        let code = StackFrame::lookup_code(frame as *const StackFrame);
        let data =
            OptimizedJSFrame::get_deoptimization_data(frame as *const OptimizedJSFrame, code, &raw mut deopt_index);
        rt::local!(
            it = DeoptimizationFrameTranslationIterator::construct(
                DeoptimizationData::frame_translation(data.arrow()),
                DeoptimizationData::translation_index(data.arrow(), deopt_index).value()
            )
        );
        let actual_argc = JavaScriptFrame::get_actual_argument_count(frame);
        rt::object!(
            literals = DeoptimizationLiteralProvider::construct(DeoptimizationData::literal_array(data.arrow()))
        );
        // registers
        // trace file
        Self::init(
            this,
            StackFrame::isolate(frame as *const StackFrame),
            StackFrame::fp(frame as *const StackFrame),
            StackFrame::fp(frame as *const StackFrame),
            it as *mut DeoptTranslationIterator,
            DeoptimizationData::protected_literal_array(data.arrow()),
            literals,
            std::ptr::null_mut::<RegisterValues>(),
            std::ptr::null_mut::<IOFILE>(),
            Code::parameter_count_without_receiver(code.arrow()) as u32,
            actual_argc,
        );
    }

    pub unsafe fn init(
        this: *mut Self,
        isolate: *mut Isolate,
        input_frame_pointer: usize,
        stack_frame_pointer: usize,
        iterator: *mut DeoptTranslationIterator,
        protected_literal_array: Tagged<ProtectedFixedArray>,
        literal_array: *const DeoptimizationLiteralProvider,
        registers: *mut RegisterValues,
        trace_file: *mut IOFILE,
        formal_parameter_count: u32,
        actual_argument_count: u32,
    ) {
        (*this).stack_frame_pointer = stack_frame_pointer;
        (*this).formal_parameter_count = formal_parameter_count;
        (*this).actual_argument_count = actual_argument_count;
        (*this).isolate = isolate;
        // Read out the 'header' translation.
        let opcode = DeoptTranslationIterator::next_opcode(iterator);
        check!(translation_opcode_is_begin(opcode), c"TranslationOpcodeIsBegin(opcode)");
        DeoptTranslationIterator::next_operand(iterator); // Skip the lookback distance.
        let count = DeoptTranslationIterator::next_operand(iterator);
        <SmallVector<TranslatedFrame, 3>>::reserve_translated_frame(&raw mut (*this).frames, count as usize);
        DeoptTranslationIterator::next_operand(iterator); // Drop JS frames count.
        if matches!(opcode, TranslationOpcode::BEGIN_WITH_FEEDBACK) {
            Self::read_update_feedback(
                this,
                iterator,
                DeoptimizationLiteralProvider::get_on_heap_literals(literal_array),
                trace_file,
            );
        }
        rt::scoped!(stack<i32, deque<i32>>, nested_counts = stack::<i32, deque<i32>>::new());
        // Read the frames
        for frame_index in 0..count {
            // Read the frame descriptor.
            {
                rt::temp!(t, TranslatedFrame);
                Self::create_next_translated_frame(
                    t.p(),
                    this,
                    iterator,
                    protected_literal_array,
                    literal_array,
                    input_frame_pointer,
                    trace_file,
                );
                <SmallVector<TranslatedFrame, 3>>::push_back_translated_frame(&raw mut (*this).frames, t.live());
            }
            let frame = <SmallVector<TranslatedFrame, 3>>::back_mut(&raw mut (*this).frames);
            // Read the values.
            let mut values_to_process = TranslatedFrame::get_value_count(frame);
            while values_to_process > 0 || !stack::<i32, deque<i32>>::empty(&raw const nested_counts) {
                if !trace_file.is_null() {
                    if stack::<i32, deque<i32>>::empty(&raw const nested_counts) {
                        // For top level values, print the value number.
                        print_f_io_file(
                            trace_file,
                            c"    %3i: ".as_ptr(),
                            rt::va!(TranslatedFrame::get_value_count(frame).wrapping_sub(values_to_process)),
                        );
                    } else {
                        // Take care of indenting for nested values.
                        print_f_io_file(trace_file, c"         ".as_ptr(), rt::va!());
                        let mut j: usize = 0;
                        while j < stack::<i32, deque<i32>>::size_2(&raw const nested_counts) {
                            print_f_io_file(trace_file, c"  ".as_ptr(), rt::va!());
                            j += 1;
                        }
                    }
                }
                let nested_count: i32 = if !trace_file.is_null() {
                    Self::create_next_translated_value_is_tracing(
                        this,
                        frame_index,
                        iterator,
                        literal_array,
                        input_frame_pointer,
                        registers,
                        trace_file,
                    )
                } else {
                    Self::create_next_translated_value_no_is_tracing(
                        this,
                        frame_index,
                        iterator,
                        literal_array,
                        input_frame_pointer,
                        registers,
                        trace_file,
                    )
                };
                if !trace_file.is_null() {
                    print_f_io_file(trace_file, c"\n".as_ptr(), rt::va!());
                }
                // Update the value count and resolve the nesting.
                values_to_process = values_to_process.wrapping_sub(1);
                if nested_count > 0 {
                    stack::<i32, deque<i32>>::push_copy::<128>(&raw mut nested_counts, &raw const values_to_process);
                    values_to_process = nested_count;
                } else {
                    while values_to_process == 0 && !stack::<i32, deque<i32>>::empty(&raw const nested_counts) {
                        values_to_process = *stack::<i32, deque<i32>>::top_mut::<128>(&raw mut nested_counts);
                        stack::<i32, deque<i32>>::pop::<128>(&raw mut nested_counts);
                    }
                }
            }
        }
        check!(
            !DeoptTranslationIterator::has_next_opcode(iterator)
                || translation_opcode_is_begin(DeoptTranslationIterator::next_opcode(iterator)),
            c"!iterator->HasNextOpcode() || TranslationOpcodeIsBegin(iterator->NextOpcode())"
        );
    }

    pub unsafe fn prepare(this: *mut Self, stack_frame_pointer: usize) {
        for frame in rt::each(
            <SmallVector<TranslatedFrame, 3>>::begin_mut(&raw mut (*this).frames),
            <SmallVector<TranslatedFrame, 3>>::end_mut(&raw mut (*this).frames),
        ) {
            TranslatedFrame::handlify(frame, Self::isolate(this));
        }
        if !(*this).feedback_vector.base.is_null() {
            (*this).feedback_vector_handle =
                handle::<Tagged<FeedbackVector>, FeedbackVector>((*this).feedback_vector, Self::isolate(this));
            (*this).feedback_vector = <Tagged<FeedbackVector>>::new();
        }
        (*this).stack_frame_pointer = stack_frame_pointer;
        Self::update_from_previously_materialized_objects(this);
    }

    pub unsafe fn get_value_by_object_index(this: *mut Self, object_index: i32) -> *mut TranslatedValue {
        check_lt_3!(
            object_index as usize,
            vector::<ObjectPosition, allocator<ObjectPosition>>::size(&raw const (*this).object_positions),
            c"static_cast<size_t>(object_index) < object_positions_.size()"
        );
        let pos = *vector::<ObjectPosition, allocator<ObjectPosition>>::index_mut(
            &raw mut (*this).object_positions,
            object_index as usize,
        );
        <SmallVector<TranslatedValue, 8>>::index_mut(
            &raw mut (*<SmallVector<TranslatedFrame, 3>>::index_mut(&raw mut (*this).frames, pos.frame_index as usize))
                .values,
            pos.value_index as usize,
        )
    }

    pub unsafe fn resolve_string_concat(this: *mut Self, slot: *mut TranslatedValue) -> Handle<HeapObject> {
        if matches!(TranslatedValue::materialization_state(slot), MaterializationState::Finished) {
            return TranslatedValue::storage(slot);
        }
        let _cmp = cmp_eq_impl_materialization_state(
            MaterializationState::Uninitialized,
            TranslatedValue::materialization_state(slot),
        );
        rt::check!(_cmp, v8_fatal, c"TranslatedValue::kUninitialized == slot->materialization_state()");
        let index = TranslatedValue::object_index(slot);
        let pos = *vector::<ObjectPosition, allocator<ObjectPosition>>::index_mut(
            &raw mut (*this).object_positions,
            index as usize,
        );
        let mut value_index = pos.value_index;
        let frame = <SmallVector<TranslatedFrame, 3>>::index_mut(&raw mut (*this).frames, pos.frame_index as usize);
        let _cmp = cmp_eq_impl_ptr_5::<TranslatedValue>(
            slot,
            <SmallVector<TranslatedValue, 8>>::index_mut(&raw mut (*frame).values, value_index as usize),
        );
        rt::check!(_cmp, v8_fatal, c"slot == &(frame->values_[value_index])");
        // TODO(dmercadier): try to avoid the recursive GetValue call.
        value_index = value_index.wrapping_add(1);
        let left_slot = <SmallVector<TranslatedValue, 8>>::index_mut(&raw mut (*frame).values, value_index as usize);
        let left = TranslatedValue::get_value(left_slot);
        // Skipping the left input that we've just processed. Note that we can't just
        // do `value_index++`, because the left input could itself be a dematerialized
        // string concatenation, in which case it will occupy multiple slots.
        Self::skip_slots(this, 1, frame, &raw mut value_index);
        let right_slot = <SmallVector<TranslatedValue, 8>>::index_mut(&raw mut (*frame).values, value_index as usize);
        let right = TranslatedValue::get_value(right_slot);
        let result = FactoryBase::<Factory>::new_cons_string_left_handle(
            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            cast::<Handle<Object>, Handle<String>, String, Object>(left),
            cast::<Handle<Object>, Handle<String>, String, Object>(right),
            AllocationType::Young,
        )
        .to_handle_checked();
        TranslatedValue::set_initialized_storage(slot, Handle::<HeapObject>::from_handle::<String>(result));
        Handle::from_handle::<String>(result)
    }

    pub unsafe fn initialize_object_at(this: *mut Self, mut slot: *mut TranslatedValue) -> Handle<HeapObject> {
        let no_gc = DisallowGarbageCollection::new();
        slot = Self::resolve_captured_object(this, slot);
        if !matches!(TranslatedValue::materialization_state(slot), MaterializationState::Finished) {
            rt::scoped!(stack<i32, deque<i32>>, worklist = stack::<i32, deque<i32>>::new());
            stack::<i32, deque<i32>>::push::<128>(&raw mut worklist, &mut TranslatedValue::object_index(slot));
            TranslatedValue::mark_finished(slot);
            while !stack::<i32, deque<i32>>::empty(&raw const worklist) {
                let index = *stack::<i32, deque<i32>>::top_mut::<128>(&raw mut worklist);
                stack::<i32, deque<i32>>::pop::<128>(&raw mut worklist);
                Self::initialize_captured_object_at(this, index, &raw mut worklist, &raw const no_gc);
            }
        }
        TranslatedValue::storage(slot)
    }

    pub unsafe fn initialize_captured_object_at(
        this: *mut Self,
        object_index: i32,
        worklist: *mut stack<i32, deque<i32>>,
        no_gc: *const DisallowGarbageCollection,
    ) {
        check_lt_3!(
            object_index as usize,
            vector::<ObjectPosition, allocator<ObjectPosition>>::size(&raw const (*this).object_positions),
            c"static_cast<size_t>(object_index) < object_positions_.size()"
        );
        let pos = *vector::<ObjectPosition, allocator<ObjectPosition>>::index_mut(
            &raw mut (*this).object_positions,
            object_index as usize,
        );
        let mut value_index = pos.value_index;
        let frame = <SmallVector<TranslatedFrame, 3>>::index_mut(&raw mut (*this).frames, pos.frame_index as usize);
        let slot = <SmallVector<TranslatedValue, 8>>::index_mut(&raw mut (*frame).values, value_index as usize);
        value_index = value_index.wrapping_add(1);
        // Note that we cannot reach this point with kCapturedStringConcats slots,
        // since they have been already finalized in ensure_object_allocated_at and
        // ensure_captured_object_allocated_at.
        let _cmp = cmp_eq_impl_materialization_state(
            MaterializationState::Finished,
            TranslatedValue::materialization_state(slot),
        );
        rt::check!(_cmp, v8_fatal, c"TranslatedValue::kFinished == slot->materialization_state()");
        check!(TranslatedValue::is_captured_object(slot), c"slot->IsCapturedObject()");
        // Ensure all fields are initialized.
        let mut children_init_index = value_index;
        let mut i: i32 = 0;
        while i < TranslatedValue::get_children_count(slot) {
            // If the field is an object that has not been initialized yet, queue it
            // for initialization (and mark it as such).
            let mut child_slot = TranslatedFrame::value_at(frame, children_init_index);
            if TranslatedValue::is_captured_object(child_slot)
                || matches!(TranslatedValue::kind(child_slot), TranslatedValueKind::DuplicatedObject)
            {
                child_slot = Self::resolve_captured_object(this, child_slot);
                if !matches!(TranslatedValue::materialization_state(child_slot), MaterializationState::Finished) {
                    let _cmp = cmp_eq_impl_materialization_state(
                        MaterializationState::Allocated,
                        TranslatedValue::materialization_state(child_slot),
                    );
                    rt::check!(_cmp, v8_fatal, c"TranslatedValue::kAllocated == child_slot->materialization_state()");
                    stack::<i32, deque<i32>>::push::<128>(worklist, &mut TranslatedValue::object_index(child_slot));
                    TranslatedValue::mark_finished(child_slot);
                }
            }
            Self::skip_slots(this, 1, frame, &raw mut children_init_index);
            i += 1;
        }
        // Read the map.
        // The map should never be materialized, so let us check we already have
        // an existing object here.
        let _cmp = cmp_eq_impl_translated_value_kind(
            TranslatedValue::kind(<SmallVector<TranslatedValue, 8>>::index_mut(
                &raw mut (*frame).values,
                value_index as usize,
            )),
            TranslatedValueKind::Tagged,
        );
        rt::check!(_cmp, v8_fatal, c"frame->values_[value_index].kind() == TranslatedValue::kTagged");
        let map = cast::<Handle<Object>, Handle<Map>, Map, Object>(TranslatedValue::get_value(<SmallVector<
            TranslatedValue,
            8,
        >>::index_mut(
            &raw mut (*frame).values,
            value_index as usize,
        )));
        check!(is_map_heap_object(map.deref().base), c"IsMap(*map)");
        value_index = value_index.wrapping_add(1);
        // Handle the special cases.
        match Map::instance_type(map.arrow().arrow()) {
            instance_types::HEAP_NUMBER_TYPE
            | instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE
            | instance_types::FIXED_DOUBLE_ARRAY_TYPE => return,
            instance_types::AWAIT_CONTEXT_TYPE
            | instance_types::BLOCK_CONTEXT_TYPE
            | instance_types::CATCH_CONTEXT_TYPE
            | instance_types::DEBUG_EVALUATE_CONTEXT_TYPE
            | instance_types::EVAL_CONTEXT_TYPE
            | instance_types::FUNCTION_CONTEXT_TYPE
            | instance_types::MODULE_CONTEXT_TYPE
            | instance_types::NATIVE_CONTEXT_TYPE
            | instance_types::SCRIPT_CONTEXT_TYPE
            | instance_types::WITH_CONTEXT_TYPE
            | instance_types::PROPERTY_ARRAY_TYPE => {
                let already_initialized_slots: i32 = 2;
                const { assert!(Context::HEADER_SIZE as usize == size_of::<PropertyArray>()) };
                const { assert!(Context::HEADER_SIZE == 2 * TAGGED_SIZE) };
                Self::initialize_first_header_field(this, frame, &raw mut value_index, slot, false, no_gc);
                Self::initialize_object_with_tagged_fields_at(
                    this,
                    frame,
                    &raw mut value_index,
                    slot,
                    DirectHandle::<Map>::from_handle(map),
                    no_gc,
                    already_initialized_slots,
                );
            }
            instance_types::FIXED_ARRAY_TYPE
            | instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE
            | instance_types::HASH_TABLE_TYPE
            | instance_types::ORDERED_HASH_MAP_TYPE
            | instance_types::ORDERED_HASH_SET_TYPE
            | instance_types::NAME_DICTIONARY_TYPE
            | instance_types::GLOBAL_DICTIONARY_TYPE
            | instance_types::NUMBER_DICTIONARY_TYPE
            | instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE
            | instance_types::SCRIPT_CONTEXT_TABLE_TYPE
            | instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE => {
                let fixed_array_header_fields: i32 = 2;
                const { assert!(FixedArrayBase::HEADER_SIZE == (2 * TAGGED_SIZE) as u32) };
                Self::initialize_first_header_field(this, frame, &raw mut value_index, slot, true, no_gc);
                Self::initialize_object_with_tagged_fields_at(
                    this,
                    frame,
                    &raw mut value_index,
                    slot,
                    DirectHandle::<Map>::from_handle(map),
                    no_gc,
                    fixed_array_header_fields,
                );
            }
            _ => {
                check!(is_js_object_map(map.deref()), c"IsJSObjectMap(*map)");
                Self::initialize_js_object_at(
                    this,
                    frame,
                    &raw mut value_index,
                    slot,
                    DirectHandle::<Map>::from_handle(map),
                    no_gc,
                );
            }
        }
        check_eq!(value_index, children_init_index, c"value_index == children_init_index");
    }

    pub unsafe fn ensure_object_allocated_at(this: *mut Self, mut slot: *mut TranslatedValue) {
        slot = Self::resolve_captured_object(this, slot);
        if matches!(TranslatedValue::kind(slot), TranslatedValueKind::CapturedStringConcat) {
            Self::resolve_string_concat(this, slot);
            return;
        }
        if matches!(TranslatedValue::materialization_state(slot), MaterializationState::Uninitialized) {
            rt::scoped!(stack<i32, deque<i32>>, worklist = stack::<i32, deque<i32>>::new());
            stack::<i32, deque<i32>>::push::<128>(&raw mut worklist, &mut TranslatedValue::object_index(slot));
            TranslatedValue::mark_allocated(slot);
            while !stack::<i32, deque<i32>>::empty(&raw const worklist) {
                let index = *stack::<i32, deque<i32>>::top_mut::<128>(&raw mut worklist);
                stack::<i32, deque<i32>>::pop::<128>(&raw mut worklist);
                Self::ensure_captured_object_allocated_at(this, index, &raw mut worklist);
            }
        }
    }
}

impl TranslatedValue {
    /// Convenience wrapper around get_raw_value (checked).
    pub unsafe fn get_smi_value(this: *const Self) -> i32 {
        let value = Self::get_raw_value(this);
        check!(is_smi_object(value), c"IsSmi(value)");
        cast::<TaggedObject, TaggedSmi, Smi, Object>(value).value()
    }
}

impl TranslatedState {
    pub unsafe fn materialize_fixed_double_array(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
        slot: *mut TranslatedValue,
        map: DirectHandle<Map>,
    ) {
        check_ge!(TranslatedValue::get_children_count(slot), 2, c"slot->GetChildrenCount() >= 2");
        let length = checked_cast_u32_i32(TranslatedValue::get_smi_value(
            <SmallVector<TranslatedValue, 8>>::index_mut(&raw mut (*frame).values, *value_index as usize),
        ));
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(length, TranslatedValue::get_children_count(slot).wrapping_sub(2));
        rt::check!(_cmp, v8_fatal, c"length == slot->GetChildrenCount() - 2");
        *value_index = (*value_index).wrapping_add(1);
        let array = cast::<Handle<FixedArrayBase>, Handle<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
            FactoryBase::<Factory>::new_fixed_double_array(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                length,
                AllocationType::Young,
            ),
        );
        check_gt_4!(length, 0, c"length > 0");
        for i in 0..length {
            check!(
                !TranslatedValue::is_captured_object(<SmallVector<TranslatedValue, 8>>::index_mut(
                    &raw mut (*frame).values,
                    *value_index as usize
                )),
                c"!frame->values_[*value_index].IsCapturedObject()"
            );
            let value = TranslatedValue::get_double_value(<SmallVector<TranslatedValue, 8>>::index_mut(
                &raw mut (*frame).values,
                *value_index as usize,
            ));
            FixedDoubleArray::set_raw(array.arrow().arrow(), i, value);
            *value_index = (*value_index).wrapping_add(1);
        }
        TranslatedValue::set_storage(slot, Handle::<HeapObject>::from_handle::<FixedDoubleArray>(array));
    }

    pub unsafe fn materialize_heap_number(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
        slot: *mut TranslatedValue,
    ) {
        check!(
            !TranslatedValue::is_captured_object(<SmallVector<TranslatedValue, 8>>::index_mut(
                &raw mut (*frame).values,
                *value_index as usize
            )),
            c"!frame->values_[*value_index].IsCapturedObject()"
        );
        let mut value = TranslatedValue::get_double_value(<SmallVector<TranslatedValue, 8>>::index_mut(
            &raw mut (*frame).values,
            *value_index as usize,
        ));
        if Float64::is_nan(&raw const value) {
            value = Float64::quiet_nan();
        }
        let box_ = FactoryBase::<Factory>::new_heap_number_young(
            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            Float64::get_scalar(&raw const value),
        );
        *value_index = (*value_index).wrapping_add(1);
        TranslatedValue::set_storage(slot, Handle::<HeapObject>::from_handle::<HeapNumber>(box_));
    }

    pub unsafe fn materialize_uninitialized_heap_number(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
        slot: *mut TranslatedValue,
    ) {
        check!(
            !TranslatedValue::is_captured_object(<SmallVector<TranslatedValue, 8>>::index_mut(
                &raw mut (*frame).values,
                *value_index as usize
            )),
            c"!frame->values_[*value_index].IsCapturedObject()"
        );
        DirectHandle::<Object>::from_handle(TranslatedValue::get_value(<SmallVector<TranslatedValue, 8>>::index_mut(
            &raw mut (*frame).values,
            *value_index as usize,
        )));
        let box_ = Handle::<HeapObject>::from_handle::<UninitializedHeapNumber>(
            FactoryBase::<Factory>::new_uninitialized_heap_number(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            ),
        );
        *value_index = (*value_index).wrapping_add(1);
        TranslatedValue::set_storage(slot, box_);
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StorageKind {
    StoreTagged,
    StoreHeapObject,
}

impl TranslatedState {
    pub unsafe fn skip_slots(
        this: *mut Self,
        mut slots_to_skip: i32,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
    ) {
        while slots_to_skip > 0 {
            let slot = <SmallVector<TranslatedValue, 8>>::index_mut(&raw mut (*frame).values, *value_index as usize);
            *value_index = (*value_index).wrapping_add(1);
            slots_to_skip -= 1;
            if TranslatedValue::is_captured_object(slot)
                || matches!(TranslatedValue::kind(slot), TranslatedValueKind::CapturedStringConcat)
            {
                slots_to_skip = slots_to_skip.wrapping_add(TranslatedValue::get_children_count(slot));
            }
        }
    }

    pub unsafe fn ensure_captured_object_allocated_at(
        this: *mut Self,
        object_index: i32,
        worklist: *mut stack<i32, deque<i32>>,
    ) {
        check_lt_3!(
            object_index as usize,
            vector::<ObjectPosition, allocator<ObjectPosition>>::size(&raw const (*this).object_positions),
            c"static_cast<size_t>(object_index) < object_positions_.size()"
        );
        let pos = *vector::<ObjectPosition, allocator<ObjectPosition>>::index_mut(
            &raw mut (*this).object_positions,
            object_index as usize,
        );
        let mut value_index = pos.value_index;
        let frame = <SmallVector<TranslatedFrame, 3>>::index_mut(&raw mut (*this).frames, pos.frame_index as usize);
        let slot = <SmallVector<TranslatedValue, 8>>::index_mut(&raw mut (*frame).values, value_index as usize);
        value_index = value_index.wrapping_add(1);
        let _cmp = cmp_eq_impl_materialization_state(
            MaterializationState::Allocated,
            TranslatedValue::materialization_state(slot),
        );
        rt::check!(_cmp, v8_fatal, c"TranslatedValue::kAllocated == slot->materialization_state()");
        check!(TranslatedValue::is_captured_object(slot), c"slot->IsCapturedObject()");
        // Read the map.
        // The map should never be materialized, so let us check we already have
        // an existing object here.
        let _cmp = cmp_eq_impl_translated_value_kind(
            TranslatedValue::kind(<SmallVector<TranslatedValue, 8>>::index_mut(
                &raw mut (*frame).values,
                value_index as usize,
            )),
            TranslatedValueKind::Tagged,
        );
        rt::check!(_cmp, v8_fatal, c"frame->values_[value_index].kind() == TranslatedValue::kTagged");
        let map = cast::<Handle<Object>, Handle<Map>, Map, Object>(TranslatedValue::get_value(<SmallVector<
            TranslatedValue,
            8,
        >>::index_mut(
            &raw mut (*frame).values,
            value_index as usize,
        )));
        check!(is_map_heap_object(map.deref().base), c"IsMap(*map)");
        value_index = value_index.wrapping_add(1);
        // Handle the special cases.
        match Map::instance_type(map.arrow().arrow()) {
            instance_types::FIXED_DOUBLE_ARRAY_TYPE => {
                // Materialize (i.e. allocate&initialize) the array and return since
                // there is no need to process the children.
                Self::materialize_fixed_double_array(
                    this,
                    frame,
                    &raw mut value_index,
                    slot,
                    DirectHandle::<Map>::from_handle(map),
                );
            }
            instance_types::HEAP_NUMBER_TYPE => {
                // Materialize (i.e. allocate&initialize) the heap number and return.
                // There is no need to process the children.
                Self::materialize_heap_number(this, frame, &raw mut value_index, slot);
            }
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => {
                // Materialize (i.e. allocate&initialize) the uninitialized heap number
                // and return.
                // There is no need to process the children.
                Self::materialize_uninitialized_heap_number(this, frame, &raw mut value_index, slot);
            }
            instance_types::FIXED_ARRAY_TYPE
            | instance_types::SCRIPT_CONTEXT_TABLE_TYPE
            | instance_types::AWAIT_CONTEXT_TYPE
            | instance_types::BLOCK_CONTEXT_TYPE
            | instance_types::CATCH_CONTEXT_TYPE
            | instance_types::DEBUG_EVALUATE_CONTEXT_TYPE
            | instance_types::EVAL_CONTEXT_TYPE
            | instance_types::FUNCTION_CONTEXT_TYPE
            | instance_types::MODULE_CONTEXT_TYPE
            | instance_types::NATIVE_CONTEXT_TYPE
            | instance_types::SCRIPT_CONTEXT_TYPE
            | instance_types::WITH_CONTEXT_TYPE
            | instance_types::HASH_TABLE_TYPE
            | instance_types::ORDERED_HASH_MAP_TYPE
            | instance_types::ORDERED_HASH_SET_TYPE
            | instance_types::NAME_DICTIONARY_TYPE
            | instance_types::GLOBAL_DICTIONARY_TYPE
            | instance_types::NUMBER_DICTIONARY_TYPE
            | instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE => {
                // Check we have the right size.
                let array_length =
                    checked_cast_u32_i32(TranslatedValue::get_smi_value(<SmallVector<TranslatedValue, 8>>::index_mut(
                        &raw mut (*frame).values,
                        value_index as usize,
                    )));
                let instance_size = <TaggedArrayBase<FixedArray, Object>>::size_for(array_length as i32);
                check_eq!(
                    instance_size,
                    TranslatedValue::get_children_count(slot).wrapping_mul(TAGGED_SIZE),
                    c"instance_size == slot->GetChildrenCount() * kTaggedSize"
                );
                // Canonicalize empty fixed array.
                if map.deref().base.base.eq(HeapObject::map(
                    ReadOnlyRoots::from_isolate(Self::isolate(this)).empty_fixed_array().base.arrow()
                        as *const HeapObject,
                )
                .base
                .base)
                    && array_length == 0
                {
                    TranslatedValue::set_storage(
                        slot,
                        Handle::<HeapObject>::from_handle::<FixedArray>(FactoryBase::<Factory>::empty_fixed_array(
                            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                        )),
                    );
                } else {
                    TranslatedValue::set_storage(
                        slot,
                        Handle::<HeapObject>::from_handle::<ByteArray>(Self::allocate_storage_for(this, slot)),
                    );
                }
                // Make sure all the remaining children (after the map) are allocated.
                Self::ensure_children_allocated(
                    this,
                    TranslatedValue::get_children_count(slot).wrapping_sub(1),
                    frame,
                    &raw mut value_index,
                    worklist,
                );
            }
            instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE => {
                // Verify that the arguments size is correct.
                let args_length = checked_cast_u32_i32(TranslatedValue::get_smi_value(
                    <SmallVector<TranslatedValue, 8>>::index_mut(&raw mut (*frame).values, value_index as usize),
                ));
                let args_size =
                    <TaggedArrayBase<SloppyArgumentsElements, Union<Smi, Hole>>>::size_for(args_length as i32);
                check_eq!(
                    args_size,
                    TranslatedValue::get_children_count(slot).wrapping_mul(TAGGED_SIZE),
                    c"args_size == slot->GetChildrenCount() * kTaggedSize"
                );
                TranslatedValue::set_storage(
                    slot,
                    Handle::<HeapObject>::from_handle::<ByteArray>(Self::allocate_storage_for(this, slot)),
                );
                // Make sure all the remaining children (after the map) are allocated.
                Self::ensure_children_allocated(
                    this,
                    TranslatedValue::get_children_count(slot).wrapping_sub(1),
                    frame,
                    &raw mut value_index,
                    worklist,
                );
            }
            instance_types::PROPERTY_ARRAY_TYPE => {
                // Check we have the right size.
                let length_or_hash = TranslatedValue::get_smi_value(<SmallVector<TranslatedValue, 8>>::index_mut(
                    &raw mut (*frame).values,
                    value_index as usize,
                ));
                let array_length = <BitField<i32, 0, 10>>::decode::<
                    { <BitField<i32, 0, 10>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_0 },
                >(length_or_hash as u32);
                let instance_size = PropertyArray::size_for(array_length);
                check_eq!(
                    instance_size,
                    TranslatedValue::get_children_count(slot).wrapping_mul(TAGGED_SIZE),
                    c"instance_size == slot->GetChildrenCount() * kTaggedSize"
                );
                TranslatedValue::set_storage(
                    slot,
                    Handle::<HeapObject>::from_handle::<ByteArray>(Self::allocate_storage_for(this, slot)),
                );
                // Make sure all the remaining children (after the map) are allocated.
                Self::ensure_children_allocated(
                    this,
                    TranslatedValue::get_children_count(slot).wrapping_sub(1),
                    frame,
                    &raw mut value_index,
                    worklist,
                );
            }
            _ => {
                Self::ensure_js_object_allocated(this, slot, DirectHandle::<Map>::from_handle(map));
                let mut remaining_children_count = TranslatedValue::get_children_count(slot).wrapping_sub(1);
                let properties_slot = TranslatedFrame::value_at(frame, value_index);
                value_index = value_index.wrapping_add(1);
                remaining_children_count = remaining_children_count.wrapping_sub(1);
                if matches!(TranslatedValue::kind(properties_slot), TranslatedValueKind::CapturedObject) {
                    // We are materializing the property array, so make sure we put the
                    // mutable heap numbers at the right places.
                    Self::ensure_properties_allocated_and_marked(
                        this,
                        properties_slot,
                        DirectHandle::<Map>::from_handle(map),
                    );
                    Self::ensure_children_allocated(
                        this,
                        TranslatedValue::get_children_count(properties_slot),
                        frame,
                        &raw mut value_index,
                        worklist,
                    );
                } else {
                    let _cmp = cmp_eq_impl_translated_value_kind(
                        TranslatedValue::kind(properties_slot),
                        TranslatedValueKind::Tagged,
                    );
                    rt::check!(_cmp, v8_fatal, c"properties_slot->kind() == TranslatedValue::kTagged");
                }
                let elements_slot = TranslatedFrame::value_at(frame, value_index);
                value_index = value_index.wrapping_add(1);
                remaining_children_count = remaining_children_count.wrapping_sub(1);
                if !is_js_array_map(map.deref()) {
                    // Handle this case with the other remaining children below.
                    value_index = value_index.wrapping_sub(1);
                    remaining_children_count = remaining_children_count.wrapping_add(1);
                } else if matches!(TranslatedValue::kind(elements_slot), TranslatedValueKind::CapturedObject) {
                    // Mark JSArray elements backing stores as unique so they are not stored
                    // in MaterializedObjectStore, as left-trimming requires the owning
                    // JSArray to be the only on-heap reference to its elements store.
                    TranslatedValue::mark_unique_captured_object(elements_slot);
                    // Handle this case with the other remaining children below.
                    value_index = value_index.wrapping_sub(1);
                    remaining_children_count = remaining_children_count.wrapping_add(1);
                } else {
                    let _cmp = cmp_eq_impl_translated_value_kind(
                        TranslatedValue::kind(elements_slot),
                        TranslatedValueKind::Tagged,
                    );
                    rt::check!(_cmp, v8_fatal, c"elements_slot->kind() == TranslatedValue::kTagged");
                    TranslatedValue::get_value(elements_slot);
                    if matches!((*this).purpose, TranslatedStatePurpose::FrameInspection) {
                        // We are materializing a JSArray for the purpose of frame inspection.
                        // If we were to construct it with the above elements value then an
                        // actual deopt later on might create another JSArray instance with
                        // the same elements store. That would violate the key assumption
                        // behind left-trimming.
                        TranslatedValue::replace_elements_array_with_copy(elements_slot);
                    }
                }
                // Make sure all the remaining children (after the map, properties store,
                // and possibly elements store) are allocated.
                Self::ensure_children_allocated(this, remaining_children_count, frame, &raw mut value_index, worklist);
            }
        }
    }
}

impl TranslatedValue {
    pub unsafe fn replace_elements_array_with_copy(this: *mut Self) {
        let elements = cast::<Handle<Object>, Handle<FixedArrayBase>, FixedArrayBase, Object>(Self::get_value(this));
        if is_fixed_double_array_heap_object(elements.deref().base) {
            Self::set_storage(
                this,
                Handle::<HeapObject>::from_handle::<FixedDoubleArray>(Factory::copy_fixed_double_array(
                    Isolate::factory(Self::isolate(this)),
                    cast::<Handle<FixedArrayBase>, Handle<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                        elements,
                    ),
                )),
            );
        } else if !FixedArrayBase::is_cow_array(elements.arrow().arrow()) {
            Self::set_storage(
                this,
                Handle::<HeapObject>::from_handle::<FixedArray>(Factory::copy_fixed_array(
                    Isolate::factory(Self::isolate(this)),
                    cast::<Handle<FixedArrayBase>, Handle<FixedArray>, FixedArray, FixedArrayBase>(elements),
                )),
            );
        }
    }
}

impl TranslatedState {
    pub unsafe fn ensure_children_allocated(
        this: *mut Self,
        count: i32,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
        worklist: *mut stack<i32, deque<i32>>,
    ) {
        // Ensure all children are allocated.
        for _ in 0..count {
            // If the field is an object that has not been allocated yet, queue it
            // for initialization (and mark it as such).
            let mut child_slot = TranslatedFrame::value_at(frame, *value_index);
            if TranslatedValue::is_captured_object(child_slot)
                || matches!(TranslatedValue::kind(child_slot), TranslatedValueKind::DuplicatedObject)
            {
                child_slot = Self::resolve_captured_object(this, child_slot);
                if matches!(TranslatedValue::kind(child_slot), TranslatedValueKind::CapturedStringConcat) {
                    Self::resolve_string_concat(this, child_slot);
                } else if matches!(
                    TranslatedValue::materialization_state(child_slot),
                    MaterializationState::Uninitialized
                ) {
                    stack::<i32, deque<i32>>::push::<128>(worklist, &mut TranslatedValue::object_index(child_slot));
                    TranslatedValue::mark_allocated(child_slot);
                }
            } else {
                // Make sure the simple values (heap numbers, etc.) are properly
                // initialized.
                TranslatedValue::get_value(child_slot);
            }
            Self::skip_slots(this, 1, frame, value_index);
        }
    }

    pub unsafe fn ensure_properties_allocated_and_marked(
        this: *mut Self,
        properties_slot: *mut TranslatedValue,
        map: DirectHandle<Map>,
    ) {
        let _cmp = cmp_eq_impl_materialization_state(
            MaterializationState::Uninitialized,
            TranslatedValue::materialization_state(properties_slot),
        );
        rt::check!(_cmp, v8_fatal, c"TranslatedValue::kUninitialized == properties_slot->materialization_state()");
        let object_storage = Self::allocate_storage_for(this, properties_slot);
        TranslatedValue::mark_allocated(properties_slot);
        TranslatedValue::set_storage(properties_slot, Handle::<HeapObject>::from_handle::<ByteArray>(object_storage));
        let raw_map = map.deref();
        let raw_object_storage = object_storage.deref();
        // Set markers for out-of-object properties.
        let descriptors = Map::instance_descriptors(map.arrow().arrow().arrow());
        let mut range = Map::iterate_own_descriptors(map.arrow().arrow().arrow());
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let index = FieldIndex::for_descriptor(raw_map, i);
            let representation = DescriptorArray::get_details(descriptors.arrow(), i).representation();
            if !index.is_inobject() && (representation.is_double() || representation.is_heap_object()) {
                let outobject_index = index.outobject_array_index();
                let array_index = outobject_index.wrapping_mul(TAGGED_SIZE);
                <PrimitiveArrayBase<ByteArray, u8>>::set(
                    raw_object_storage.arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
                    array_index,
                    StorageKind::StoreHeapObject as u8,
                );
            }
            InternalIndex::inc(&raw mut begin);
        }
    }

    pub unsafe fn allocate_storage_for(this: *mut Self, slot: *mut TranslatedValue) -> Handle<ByteArray> {
        let allocate_size = ByteArray::length_for(TranslatedValue::get_children_count(slot).wrapping_mul(TAGGED_SIZE));
        // It is important to allocate all the objects tenured so that the marker
        // does not visit them.
        let object_storage = FactoryBase::<Factory>::new_byte_array(
            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
            allocate_size,
            AllocationType::Old,
            AllocationAlignment::TaggedAligned,
        );
        let raw_object_storage = object_storage.deref();
        let object_storage_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            object_storage.arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..object_storage_len {
            <PrimitiveArrayBase<ByteArray, u8>>::set(
                raw_object_storage.arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
                i as i32,
                StorageKind::StoreTagged as u8,
            );
        }
        object_storage
    }

    pub unsafe fn ensure_js_object_allocated(this: *mut Self, slot: *mut TranslatedValue, map: DirectHandle<Map>) {
        check!(is_js_object_map(map.deref()), c"IsJSObjectMap(*map)");
        check_eq!(
            Map::instance_size(map.arrow().arrow().arrow()),
            TranslatedValue::get_children_count(slot).wrapping_mul(TAGGED_SIZE),
            c"map->instance_size() == slot->GetChildrenCount() * kTaggedSize"
        );
        let object_storage = Self::allocate_storage_for(this, slot);
        // Now we handle the interesting (JSObject) case.
        let raw_map = map.deref();
        let raw_object_storage = object_storage.deref();
        let descriptors = Map::instance_descriptors(map.arrow().arrow().arrow());
        // Set markers for in-object properties.
        let mut range = Map::iterate_own_descriptors(raw_map.arrow());
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let index = FieldIndex::for_descriptor(raw_map, i);
            let representation = DescriptorArray::get_details(descriptors.arrow(), i).representation();
            if index.is_inobject() && (representation.is_double() || representation.is_heap_object()) {
                check_ge!(
                    index.offset_in_words(),
                    FixedArray::offset_of_data_start_fixed_array() / TAGGED_SIZE,
                    c"index.offset_in_words() >= FixedArray::template OffsetOfDataStart<FixedArray>() / kTaggedSize"
                );
                let array_index = index
                    .offset_in_words()
                    .wrapping_mul(TAGGED_SIZE)
                    .wrapping_sub(FixedArray::offset_of_data_start_fixed_array());
                <PrimitiveArrayBase<ByteArray, u8>>::set(
                    raw_object_storage.arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
                    array_index,
                    StorageKind::StoreHeapObject as u8,
                );
            }
            InternalIndex::inc(&raw mut begin);
        }
        TranslatedValue::set_storage(slot, Handle::<HeapObject>::from_handle::<ByteArray>(object_storage));
    }

    pub unsafe fn get_resolved_slot(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: i32,
    ) -> *mut TranslatedValue {
        let mut slot = TranslatedFrame::value_at(frame, value_index);
        if matches!(TranslatedValue::kind(slot), TranslatedValueKind::DuplicatedObject) {
            slot = Self::resolve_captured_object(this, slot);
        }
        let _cmp = cmp_ne_impl_materialization_state(
            TranslatedValue::materialization_state(slot),
            MaterializationState::Uninitialized,
        );
        rt::check!(_cmp, v8_fatal, c"slot->materialization_state() != TranslatedValue::kUninitialized");
        slot
    }

    pub unsafe fn get_resolved_slot_and_advance(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
    ) -> *mut TranslatedValue {
        let slot = Self::get_resolved_slot(this, frame, *value_index);
        Self::skip_slots(this, 1, frame, value_index);
        slot
    }

    pub unsafe fn get_value_and_advance(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
    ) -> DirectHandle<Object> {
        let slot = Self::get_resolved_slot(this, frame, *value_index);
        Self::skip_slots(this, 1, frame, value_index);
        DirectHandle::from_handle(TranslatedValue::get_value(slot))
    }

    pub unsafe fn prepare_object_for_layout_change(
        this: *mut Self,
        object_storage: Handle<HeapObject>,
        children_count: i32,
        no_gc: *const DisallowGarbageCollection,
    ) {
        // Notify the concurrent marker about the layout change.
        Heap::notify_object_layout_change(
            Isolate::heap_mut(Self::isolate(this)),
            object_storage.deref_heap_object(),
            no_gc,
            InvalidateRecordedSlots::new(false),
            InvalidateExternalPointerSlots::new(false),
            0,
        );
        // Finish any sweeping so that it becomes safe to overwrite the ByteArray
        // headers. See chromium:1228036.
        Heap::ensure_sweeping_completed_for_object(
            Isolate::heap_mut(Self::isolate(this)),
            object_storage.deref_heap_object(),
        );
    }

    pub unsafe fn initialize_js_object_at(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
        mut slot: *mut TranslatedValue,
        map: DirectHandle<Map>,
        no_gc: *const DisallowGarbageCollection,
    ) {
        let object_storage = cast::<Handle<HeapObject>, Handle<HeapObject>, HeapObject, HeapObject>((*slot).storage);
        let children_count = TranslatedValue::get_children_count(slot);
        // The object should have at least a map and some payload.
        check_ge!(children_count, 2, c"children_count >= 2");
        Self::prepare_object_for_layout_change(this, object_storage, children_count, no_gc);
        // Fill the property array field.
        let properties = Self::get_value_and_advance(this, frame, value_index);
        <TaggedField<Object>>::store_i32::<TaggedObject>(
            object_storage.deref_heap_object(),
            offset_of!(JSObject, base.properties_or_hash) as i32,
            properties.deref_object(),
        );
        write_barrier!(
            object_storage.deref_heap_object(),
            offset_of!(JSObject, base.properties_or_hash) as i32,
            properties.deref_object()
        );
        // For all the other fields we first look at the fixed array and check the
        // marker to see if we store an unboxed double.
        for i in 2..children_count {
            slot = Self::get_resolved_slot_and_advance(this, frame, value_index);
            // Read out the marker and ensure the field is consistent with
            // what the markers in the storage say (note that all heap numbers
            // should be fully initialized by now).
            let offset = i.wrapping_mul(TAGGED_SIZE);
            let marker = HeapObject::read_field::<u8>(object_storage.arrow_heap_object().arrow(), offset as usize);
            let instance_type = Map::instance_type(map.arrow().arrow().arrow());
            if is_js_function(instance_type) && offset as usize == offset_of!(JSFunction, dispatch_handle) {
                // The JSDispatchHandle will be materialized as a number, but we need
                // the raw value here. TODO(saelo): can we implement "proper" support
                // for JSDispatchHandles in the deoptimizer?
                let field_value = DirectHandle::<Object>::from_handle(TranslatedValue::get_value(slot));
                {
                    rt::check!(is_number(field_value.deref_object()), v8_fatal, c"IsNumber(*field_value)");
                }
                let mut handle = JSDispatchHandle::new(rt::f64_to_u32(Object::number_value(cast::<
                    TaggedObject,
                    TaggedUnion<Number, TaggedObject>,
                    Number,
                    Object,
                >(
                    field_value.deref_object(),
                ))));
                HeapObject::write_field::<u32>(
                    object_storage.arrow_heap_object().arrow(),
                    offset_of!(JSFunction, dispatch_handle),
                    *JSDispatchHandle::value_mut(&raw mut handle),
                );
                continue;
            }
            if is_js_regexp(instance_type) && offset as usize == offset_of!(JSRegExp, data) {
                let field_value = DirectHandle::<HeapObject>::from_handle(TranslatedValue::storage(slot));
                // If the value comes from the DeoptimizationLiteralArray, it is a
                // RegExpDataWrapper as we can't store TrustedSpace values in a FixedArray
                // directly.
                let value: Tagged<RegExpData> = if is::<
                    TaggedHeapObject,
                    CastTraitsImpl<RegExpDataWrapper>,
                    HeapObject,
                    CastTraitsRegExpDataWrapper,
                    (),
                    false,
                    (),
                    CastTraitsRegExpDataWrapper,
                    (),
                    false,
                    (),
                    (),
                    (),
                    (),
                >(field_value.deref_heap_object())
                {
                    RegExpDataWrapper::data(
                        cast::<TaggedHeapObject, Tagged<RegExpDataWrapper>, RegExpDataWrapper, HeapObject>(
                            field_value.deref_heap_object(),
                        )
                        .arrow(),
                        IsolateForSandbox::new::<Isolate>(Self::isolate(this)),
                    )
                } else {
                    checked_cast::<
                        TaggedHeapObject,
                        Tagged<RegExpData>,
                        RegExpData,
                        HeapObject,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        false,
                    >(field_value.deref_heap_object())
                };
                HeapObject::raw_trusted_pointer_field(
                    object_storage.arrow_heap_object().arrow(),
                    offset,
                    CppHeapPointerTagRange::new(REGEXP_DATA_TRUSTED_POINTER_TAG),
                )
                .release_store(<Tagged<ExposedTrustedObject>>::from_tagged::<RegExpData>(value));
                WriteBarrier::for_trusted_pointer(
                    object_storage.deref_heap_object(),
                    HeapObject::raw_trusted_pointer_field(
                        object_storage.deref_heap_object().arrow(),
                        offset,
                        CppHeapPointerTagRange::new(REGEXP_DATA_TRUSTED_POINTER_TAG),
                    ),
                    value.base,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                continue;
            }
            if marker as i32 == StorageKind::StoreHeapObject as i32 {
                let field_value = DirectHandle::<HeapObject>::from_handle(TranslatedValue::storage(slot));
                <TaggedField<Object>>::store_i32::<TaggedObject>(
                    object_storage.deref_heap_object(),
                    offset,
                    TaggedObject::from_tagged_impl(field_value.deref_heap_object().base),
                );
                WriteBarrier::for_value_heap_object(
                    object_storage.deref_heap_object(),
                    HeapObject::raw_maybe_weak_field(object_storage.deref_heap_object().arrow(), offset),
                    field_value.deref_heap_object(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                continue;
            }
            let _cmp = cmp_eq_impl_storage_kind(StorageKind::StoreTagged, marker);
            rt::check!(_cmp, v8_fatal, c"kStoreTagged == marker");
            let field_value = DirectHandle::<Object>::from_handle(TranslatedValue::get_value(slot));
            <TaggedField<Object>>::store_i32::<TaggedObject>(
                object_storage.deref_heap_object(),
                offset,
                field_value.deref_object(),
            );
            write_barrier!(object_storage.deref_heap_object(), offset, field_value.deref_object());
        }
        HeapObject::set_map_isolate::<Isolate>(
            object_storage.arrow_heap_object().arrow(),
            Self::isolate(this),
            map.deref(),
            RELEASE_STORE,
        );
    }

    pub unsafe fn initialize_first_header_field(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
        slot: *mut TranslatedValue,
        is_fixed_array: bool,
        no_gc: *const DisallowGarbageCollection,
    ) {
        let object_storage = cast::<Handle<HeapObject>, Handle<HeapObject>, HeapObject, HeapObject>((*slot).storage);
        let children_count = TranslatedValue::get_children_count(slot);
        // Skip the writes if we already have the canonical empty fixed array.
        if object_storage.deref_heap_object().base.eq(ReadOnlyRoots::from_isolate(Self::isolate(this))
            .empty_fixed_array()
            .base
            .base
            .base)
        {
            check_eq!(2, children_count, c"2 == children_count");
            let length_value = Self::get_value_and_advance(this, frame, value_index);
            let _cmp = cmp_eq_impl_object_smi(length_value.deref_object(), Smi::from_int(0));
            rt::check!(_cmp, v8_fatal, c"*length_value == Smi::FromInt(0)");
            return;
        }
        Self::prepare_object_for_layout_change(this, object_storage, children_count, no_gc);
        let resolved_slot = Self::get_resolved_slot_and_advance(this, frame, value_index);
        let offset = TAGGED_SIZE;
        if is_fixed_array {
            relaxed_store_i32(
                HeapObject::ptr(object_storage.deref_heap_object().arrow())
                    .wrapping_add(offset as usize)
                    .wrapping_sub(HEAP_OBJECT_TAG as usize) as *mut i32,
                checked_cast_u32_i32(TranslatedValue::get_smi_value(resolved_slot)) as i32,
            );
        } else {
            let field_value = DirectHandle::<Object>::from_handle(TranslatedValue::get_value(resolved_slot));
            <TaggedField<Object>>::store_i32::<TaggedObject>(
                object_storage.deref_heap_object(),
                offset,
                field_value.deref_object(),
            );
            write_barrier!(object_storage.deref_heap_object(), offset, field_value.deref_object());
        }
    }

    pub unsafe fn initialize_object_with_tagged_fields_at(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        value_index: *mut i32,
        mut slot: *mut TranslatedValue,
        map: DirectHandle<Map>,
        no_gc: *const DisallowGarbageCollection,
        consumed_slots: i32,
    ) {
        let object_storage = cast::<Handle<HeapObject>, Handle<HeapObject>, HeapObject, HeapObject>((*slot).storage);
        let children_count = TranslatedValue::get_children_count(slot);
        if consumed_slots == children_count {
            return;
        }
        // Write the fields to the object.
        for i in consumed_slots..children_count {
            slot = Self::get_resolved_slot_and_advance(this, frame, value_index);
            let offset = i.wrapping_mul(TAGGED_SIZE);
            let marker = HeapObject::read_field::<u8>(object_storage.arrow_heap_object().arrow(), offset as usize);
            let field_value: DirectHandle<Object> = if i > 1 && marker as i32 == StorageKind::StoreHeapObject as i32 {
                DirectHandle::<Object>::from_handle_heap_object(TranslatedValue::storage(slot))
            } else {
                check!(marker as i32 == StorageKind::StoreTagged as i32 || i == 1, c"marker == kStoreTagged || i == 1");
                DirectHandle::<Object>::from_handle(TranslatedValue::get_value(slot))
            };
            <TaggedField<Object>>::store_i32::<TaggedObject>(
                object_storage.deref_heap_object(),
                offset,
                field_value.deref_object(),
            );
            write_barrier!(object_storage.deref_heap_object(), offset, field_value.deref_object());
        }
        HeapObject::set_map_isolate::<Isolate>(
            object_storage.arrow_heap_object().arrow(),
            Self::isolate(this),
            map.deref(),
            RELEASE_STORE,
        );
    }

    pub unsafe fn resolve_captured_object(this: *mut Self, mut slot: *mut TranslatedValue) -> *mut TranslatedValue {
        if matches!(TranslatedValue::kind(slot), TranslatedValueKind::UniqueCapturedObject) {
            return slot;
        }
        while matches!(TranslatedValue::kind(slot), TranslatedValueKind::DuplicatedObject) {
            slot = Self::get_value_by_object_index(this, TranslatedValue::object_index(slot));
        }
        check!(matches!(TranslatedValue::kind(slot), TranslatedValueKind::CapturedObject) || matches!(TranslatedValue::kind(slot), TranslatedValueKind::CapturedStringConcat), c"slot->kind() == TranslatedValue::kCapturedObject || slot->kind() == TranslatedValue::kCapturedStringConcat");
        slot
    }

    pub unsafe fn get_frame_from_js_frame_index(this: *mut Self, mut jsframe_index: i32) -> *mut TranslatedFrame {
        for i in 0..<SmallVector<TranslatedFrame, 3>>::size(&raw const (*this).frames) {
            if TranslatedFrame::is_java_script_frame(TranslatedFrame::kind(
                <SmallVector<TranslatedFrame, 3>>::index_mut(&raw mut (*this).frames, i),
            )) {
                if jsframe_index > 0 {
                    jsframe_index -= 1;
                } else {
                    return <SmallVector<TranslatedFrame, 3>>::index_mut(&raw mut (*this).frames, i);
                }
            }
        }
        std::ptr::null_mut::<TranslatedFrame>()
    }

    pub unsafe fn get_arguments_info_from_js_frame_index(
        this: *mut Self,
        mut jsframe_index: i32,
        args_count: *mut i32,
    ) -> *mut TranslatedFrame {
        let mut i: usize = 0;
        while i < <SmallVector<TranslatedFrame, 3>>::size(&raw const (*this).frames) {
            if TranslatedFrame::is_java_script_frame(TranslatedFrame::kind(
                <SmallVector<TranslatedFrame, 3>>::index_mut(&raw mut (*this).frames, i),
            )) {
                if jsframe_index > 0 {
                    jsframe_index -= 1;
                } else {
                    let _cmp = cmp_eq_impl_translated_frame_kind(
                        TranslatedFrame::kind(<SmallVector<TranslatedFrame, 3>>::index_mut(&raw mut (*this).frames, i)),
                        TranslatedFrameKind::UnoptimizedFunction,
                    );
                    rt::check!(_cmp, v8_fatal, c"frames_[i].kind() == TranslatedFrame::kUnoptimizedFunction");
                    // We have the JS function frame, now check if it has arguments
                    // adaptor.
                    if i > 0
                        && matches!(
                            TranslatedFrame::kind(<SmallVector<TranslatedFrame, 3>>::index_mut(
                                &raw mut (*this).frames,
                                i - 1
                            )),
                            TranslatedFrameKind::InlinedExtraArguments
                        )
                    {
                        *args_count = TranslatedFrame::height(<SmallVector<TranslatedFrame, 3>>::index_mut(
                            &raw mut (*this).frames,
                            i - 1,
                        )) as i32;
                        return <SmallVector<TranslatedFrame, 3>>::index_mut(&raw mut (*this).frames, i - 1);
                    }
                    *args_count = BytecodeArray::parameter_count(
                        TranslatedFrame::bytecode_array(<SmallVector<TranslatedFrame, 3>>::index_mut(
                            &raw mut (*this).frames,
                            i,
                        ))
                        .arrow()
                        .arrow()
                        .arrow(),
                    ) as i32;
                    return <SmallVector<TranslatedFrame, 3>>::index_mut(&raw mut (*this).frames, i);
                }
            }
            i += 1;
        }
        std::ptr::null_mut::<TranslatedFrame>()
    }

    /// Store newly materialized values into the isolate.
    pub unsafe fn store_materialized_values_and_deopt(this: *mut Self, frame: *mut JavaScriptFrame) {
        let materialized_store = Isolate::materialized_object_store((*this).isolate);
        let mut previously_materialized_objects =
            MaterializedObjectStore::get(materialized_store, (*this).stack_frame_pointer);
        let marker =
            Handle::<Object>::from_handle::<ArgumentsMarker>(FactoryBase::<Factory>::arguments_marker::<Isolate>(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ));
        let length = checked_cast_u32_usize(vector::<ObjectPosition, allocator<ObjectPosition>>::size(
            &raw const (*this).object_positions,
        ));
        let mut new_store = false;
        if previously_materialized_objects.is_null() {
            previously_materialized_objects =
                DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                    length,
                    AllocationType::Old,
                    AllocationHint::new(),
                ));
            for i in 0..length {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    previously_materialized_objects.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i,
                    marker.deref_object(),
                    DEFAULT_MODE,
                );
            }
            new_store = true;
        }
        check_eq_2!(
            length,
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                previously_materialized_objects.arrow().arrow().arrow() as *const FixedArrayBase
            )),
            c"length == previously_materialized_objects->ulength().value()"
        );
        let mut value_changed = false;
        for i in 0..length {
            let pos = *vector::<ObjectPosition, allocator<ObjectPosition>>::index_mut(
                &raw mut (*this).object_positions,
                i as usize,
            );
            let value_info = <SmallVector<TranslatedValue, 8>>::index_mut(
                &raw mut (*<SmallVector<TranslatedFrame, 3>>::index_mut(
                    &raw mut (*this).frames,
                    pos.frame_index as usize,
                ))
                .values,
                pos.value_index as usize,
            );
            check!(TranslatedValue::is_materialized_object(value_info), c"value_info->IsMaterializedObject()");
            // Skip duplicate objects (i.e., those that point to some other object id).
            if TranslatedValue::object_index(value_info) as u32 != i {
                continue;
            }
            let previous_value = DirectHandle::<Object>::with_object_object(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    previously_materialized_objects.arrow().arrow().arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                (*this).isolate,
            );
            let mut value =
                DirectHandle::<Object>::with_object_object(TranslatedValue::get_raw_value(value_info), (*this).isolate);
            if !(value.is_identical_to::<Object>(marker)
                || matches!(TranslatedValue::kind(value_info), TranslatedValueKind::UniqueCapturedObject))
            {
                if previous_value.deref_object().base.eq(marker.deref_object().base) {
                    if is_smi_object(value.deref_object()) {
                        value = DirectHandle::<Object>::from_handle_heap_number(
                            FactoryBase::<Factory>::new_heap_number_young(
                                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                                Object::number_value_object(value.deref_object()),
                            ),
                        );
                    }
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        previously_materialized_objects.arrow().arrow().arrow()
                            as *mut TaggedArrayBase<FixedArray, Object>,
                        i,
                        value.deref_object(),
                        DEFAULT_MODE,
                    );
                    value_changed = true;
                } else {
                    check!(previous_value.deref_object().base.eq(value.deref_object().base) || (is_heap_number(previous_value.deref_object()) && is_smi_object(value.deref_object()) && Object::number_value_object(previous_value.deref_object()) == Object::number_value_object(value.deref_object())), c"*previous_value == *value || (IsHeapNumber(*previous_value) && IsSmi(*value) && Object::NumberValue(*previous_value) == Object::NumberValue(*value))");
                }
            }
        }
        if new_store && value_changed {
            MaterializedObjectStore::set(
                materialized_store,
                (*this).stack_frame_pointer,
                previously_materialized_objects,
            );
            let _cmp = cmp_eq_impl_translated_frame_kind(
                TranslatedFrame::kind(<SmallVector<TranslatedFrame, 3>>::index_mut(&raw mut (*this).frames, 0)),
                TranslatedFrameKind::UnoptimizedFunction,
            );
            rt::check!(_cmp, v8_fatal, c"frames_[0].kind() == TranslatedFrame::kUnoptimizedFunction");
            let _cmp = cmp_eq_impl_js_function(
                JavaScriptFrame::function(frame),
                TranslatedValue::get_raw_value(TranslatedFrame::front(<SmallVector<TranslatedFrame, 3>>::index_mut(
                    &raw mut (*this).frames,
                    0,
                ))),
            );
            rt::check!(_cmp, v8_fatal, c"frame->function() == frames_[0].front().GetRawValue()");
            Deoptimizer::deoptimize_function(
                JavaScriptFrame::function(frame),
                LazyDeoptimizeReason::FrameValueMaterialized,
                StackFrame::lookup_code(frame as *const StackFrame),
            );
        }
    }

    pub unsafe fn update_from_previously_materialized_objects(this: *mut Self) {
        let materialized_store = Isolate::materialized_object_store((*this).isolate);
        let previously_materialized_objects =
            MaterializedObjectStore::get(materialized_store, (*this).stack_frame_pointer);
        // If we have no previously materialized objects, there is nothing to do.
        if previously_materialized_objects.is_null() {
            return;
        }
        let marker =
            DirectHandle::<Object>::from_handle_arguments_marker(FactoryBase::<Factory>::arguments_marker::<Isolate>(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ));
        let length = checked_cast_u32_usize(vector::<ObjectPosition, allocator<ObjectPosition>>::size(
            &raw const (*this).object_positions,
        ));
        check_eq_2!(
            length,
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                previously_materialized_objects.arrow().arrow().arrow() as *const FixedArrayBase
            )),
            c"length == previously_materialized_objects->ulength().value()"
        );
        for i in 0..length {
            // For a previously materialized objects, inject their value into the
            // translated values.
            if <TaggedArrayBase<FixedArray, Object>>::get(
                previously_materialized_objects.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )
            .base
            .ne(marker.deref_object().base)
            {
                let pos = *vector::<ObjectPosition, allocator<ObjectPosition>>::index_mut(
                    &raw mut (*this).object_positions,
                    i as usize,
                );
                let value_info = <SmallVector<TranslatedValue, 8>>::index_mut(
                    &raw mut (*<SmallVector<TranslatedFrame, 3>>::index_mut(
                        &raw mut (*this).frames,
                        pos.frame_index as usize,
                    ))
                    .values,
                    pos.value_index as usize,
                );
                check!(TranslatedValue::is_materialized_object(value_info), c"value_info->IsMaterializedObject()");
                if matches!(TranslatedValue::kind(value_info), TranslatedValueKind::CapturedObject)
                    || matches!(TranslatedValue::kind(value_info), TranslatedValueKind::CapturedStringConcat)
                {
                    let object = Handle::<Object>::with_object_object(
                        <TaggedArrayBase<FixedArray, Object>>::get(
                            previously_materialized_objects.arrow().arrow().arrow()
                                as *const TaggedArrayBase<FixedArray, Object>,
                            i,
                        ),
                        (*this).isolate,
                    );
                    check!(is_heap_object(object.deref_object()), c"IsHeapObject(*object)");
                    TranslatedValue::set_initialized_storage(
                        value_info,
                        cast::<Handle<Object>, Handle<HeapObject>, HeapObject, Object>(object),
                    );
                }
            }
        }
    }

    pub unsafe fn verify_materialized_objects(this: *mut Self) {}

    pub unsafe fn do_update_feedback(this: *mut Self, reason: DeoptimizeReason) -> bool {
        if !(*this).feedback_vector_handle.base.is_null() {
            check!(!(*this).feedback_slot.is_invalid(), c"!feedback_slot_.IsInvalid()");
            Isolate::count_usage(Self::isolate(this), UseCounterFeature::DeoptimizerDisableSpeculation);
            rt::local!(
                nexus = FeedbackNexus::construct(
                    Self::isolate(this),
                    (*this).feedback_vector_handle,
                    (*this).feedback_slot
                )
            );
            match reason {
                DeoptimizeReason::OutOfBounds => {
                    FeedbackNexus::next_speculation_mode(nexus, SpeculationMode::DisallowBoundsCheckSpeculation);
                }
                _ => {
                    FeedbackNexus::set_speculation_mode(nexus, SpeculationMode::DisallowSpeculation);
                }
            }
            return true;
        }
        false
    }

    pub unsafe fn read_update_feedback(
        this: *mut Self,
        iterator: *mut DeoptTranslationIterator,
        literal_array: Tagged<DeoptimizationLiteralArray>,
        trace_file: *mut IOFILE,
    ) {
        let _cmp = cmp_eq_impl_translation_opcode(
            TranslationOpcode::UPDATE_FEEDBACK,
            DeoptTranslationIterator::next_opcode(iterator),
        );
        rt::check!(_cmp, v8_fatal, c"TranslationOpcode::UPDATE_FEEDBACK == iterator->NextOpcode()");
        (*this).feedback_vector = cast::<TaggedObject, Tagged<FeedbackVector>, FeedbackVector, Object>(
            DeoptimizationLiteralArray::get(literal_array.arrow(), DeoptTranslationIterator::next_operand(iterator)),
        );
        (*this).feedback_slot = FeedbackSlot::with_id(DeoptTranslationIterator::next_operand(iterator));
        if !trace_file.is_null() {
            print_f_io_file(
                trace_file,
                c"  reading FeedbackVector (slot %d)\n".as_ptr(),
                rt::va!((*this).feedback_slot.to_int()),
            );
        }
    }
}
