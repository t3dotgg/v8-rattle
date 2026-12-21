// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/translated-state.cc, src/deoptimizer/translated-state.h

use crate::instance_types;
use crate::include::v8_internal::{CppHeapPointerTagRange, HEAP_OBJECT_TAG, NULL_ADDRESS};
use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::deque::deque;
use crate::lib::ios::{dec_plain, hex_plain};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator};
use crate::lib::optional::{NULLOPT, optional_2, optional_3};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::stack::stack;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::atomicops::relaxed_store_i32;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
use crate::src::base::logging::{
    check, check_3, check_eq, check_ge, check_gt_2, check_lt, check_lt_2, cmp_eq_impl_5, cmp_eq_impl_i32_lhs, fatal,
    unimplemented, unreachable, v8_fatal,
};
use crate::src::base::memory::{memory, read_unaligned_value_2};
use crate::src::base::numerics::safe_conversions::{checked_cast_u32_i32, checked_cast_u32_usize};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{InvalidateExternalPointerSlots, InvalidateRecordedSlots, JSDispatchHandle};
use crate::src::codegen::register_base::{RegisterBase, print_xmm_register};
use crate::src::codegen::safepoint_table_base::SafepointEntryBase;
use crate::src::codegen::x64::register_x64::register_name_xmm_register;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, CreateArgumentsType, RELEASE_STORE, SYSTEM_POINTER_SIZE,
    SpeculationMode, TAGGED_SIZE, print_create_arguments_type,
};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::logging::{cmp_eq_impl_lhs_js_function, cmp_eq_impl_lhs_object_smi};
use crate::src::copies::base::overflowing_math::add_with_wraparound;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, LazyDeoptimizeReason};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::frame_description::RegisterValues;
use crate::src::deoptimizer::translation_opcode::{
    TranslationOpcode, translation_opcode_is_begin, translation_opcode_operand_count,
};
use crate::src::diagnostics::disasm::NameConverter;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::frames::{JavaScriptFrame, OptimizedJSFrame};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::numbers::conversions::double_to_smi_integer;
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{CastTraitsImpl, cast, checked_cast, is, sbx_cast_union};
use crate::src::objects::contexts::Context;
use crate::src::objects::deoptimization_data::{
    DeoptTranslationIterator, DeoptimizationFrameTranslationIterator, DeoptimizationLiteral,
    DeoptimizationLiteralArray, DeoptimizationLiteralKind,
};
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, ProtectedFixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray};
use crate::src::objects::heap_object::{
    CastTraitsRegExpDataWrapper, HeapObject, is_fixed_double_array_heap_object, is_heap_number,
    is_heap_number_heap_object, is_map_heap_object,
};
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::{is_js_array_map, is_js_function, is_js_object_map, is_js_regexp};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_regexp::{JSRegExp, RegExpData, RegExpDataWrapper};
use crate::src::objects::map::Map;
use crate::src::objects::object_macros::write_barrier;
use crate::src::objects::object_predicates::{is_heap_object, is_number, is_smi_object};
use crate::src::objects::objects::{
    Brief, CastTraitsBytecodeArray, CastTraitsRegExpData, Object, WriteBarrierMode, print_brief, short_print,
};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::union::{Number, Union};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer_tag::REGEXP_DATA_TRUSTED_POINTER_TAG;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot, print_feedback_slot, printf_io_file};
use crate::src::wasm::value_type::ValueKind;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::numbers::conversions::is_smi_double};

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
    pub container: Ptr<TranslatedState>,
    /// Contains the materialized value or the
    /// byte-array that will be later morphed into
    /// the materialized object.
    pub storage: Handle_2<HeapObject>,
    /// kind is kSimd128.
    pub simd128_value: Simd128,
}

impl TranslatedValue {
    /// kind kTagged. After handlification it is always nullptr.
    #[inline(always)]
    pub unsafe fn raw_literal_value(&self) -> Ptr<TaggedObject> {
        Ptr::new(&raw const self.simd128_value as *mut TaggedObject)
    }

    /// kind is kUInt32 or BoolBit.
    #[inline(always)]
    pub unsafe fn uint32_value_value(&self) -> Ptr<u32> { Ptr::new(&raw const self.simd128_value as *mut u32) }

    /// kind is kInt32.
    #[inline(always)]
    pub unsafe fn int32_value_value(&self) -> Ptr<i32> { Ptr::new(&raw const self.simd128_value as *mut i32) }

    /// kind is Uint64ToBigInt.
    #[inline(always)]
    pub unsafe fn uint64_value_value(&self) -> Ptr<usize> { Ptr::new(&raw const self.simd128_value as *mut usize) }

    /// kind is kInt64 or Int64ToBigInt.
    #[inline(always)]
    pub unsafe fn int64_value_value(&self) -> Ptr<isize> { Ptr::new(&raw const self.simd128_value as *mut isize) }

    /// kind is kFloat
    #[inline(always)]
    pub unsafe fn float_value_value(&self) -> Ptr<Float32> { Ptr::new(&raw const self.simd128_value as *mut Float32) }

    /// kind is kDouble or HoleyDouble
    #[inline(always)]
    pub unsafe fn double_value_value(&self) -> Ptr<Float64> { Ptr::new(&raw const self.simd128_value as *mut Float64) }

    /// kind is DuplicatedObject or is_captured_object().
    #[inline(always)]
    pub unsafe fn materialization_info(&self) -> Ptr<MaterializedObjectInfo> {
        Ptr::new(&raw const self.simd128_value as *mut MaterializedObjectInfo)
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
    pub unsafe fn new(container: Ptr<TranslatedState>, kind: TranslatedValueKind) -> Self {
        Self {
            kind,
            materialization_state: MaterializationState::Uninitialized,
            container,
            storage: Handle_2::new(),
            simd128_value: rt::room!(Simd128),
        }
    }

    #[inline]
    pub unsafe fn kind(&self) -> TranslatedValueKind { self.kind }

    #[inline]
    pub unsafe fn is_captured_object(&self) -> bool {
        matches!(self.kind(), TranslatedValueKind::CapturedObject)
            || matches!(self.kind(), TranslatedValueKind::UniqueCapturedObject)
    }

    #[inline]
    pub unsafe fn materialization_state(&self) -> MaterializationState { self.materialization_state }

    #[inline]
    pub unsafe fn set_storage(&self, storage: Handle_2<HeapObject>) { self.m().storage = storage; }

    #[inline]
    pub unsafe fn mark_finished(&self) { self.m().materialization_state = MaterializationState::Finished; }

    #[inline]
    pub unsafe fn mark_allocated(&self) { self.m().materialization_state = MaterializationState::Allocated; }

    #[inline]
    pub unsafe fn mark_unique_captured_object(&self) {
        rt::dcheck!(matches!(self.kind(), TranslatedValueKind::CapturedObject));
        self.m().kind = TranslatedValueKind::UniqueCapturedObject;
    }

    #[inline]
    // DCHECK_NE(materialization_state(), kUninitialized);
    pub unsafe fn storage(&self) -> Handle_2<HeapObject> { self.storage }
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
    pub return_kind: optional_2<ValueKind>,
    /// Only for Kind == kLiftOffFunction
    pub wasm_function_index: i32,
}

impl TranslatedFrame {
    #[inline(always)]
    pub unsafe fn shared_info_value(&self) -> Ptr<Handle_2<SharedFunctionInfo>> {
        Ptr::new(&raw const self.raw_shared_info as *mut Handle_2<SharedFunctionInfo>)
    }

    #[inline(always)]
    pub unsafe fn bytecode_array_value(&self) -> Ptr<Handle_2<BytecodeArray>> {
        Ptr::new(&raw const self.raw_bytecode_array as *mut Handle_2<BytecodeArray>)
    }
}

impl TranslatedFrame {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().kind = other.kind;
        self.m().bytecode_offset = other.bytecode_offset;
        *self.raw_shared_info.p().cast::<TranslatedFrameUnion>().m() =
            *other.raw_shared_info.p().cast::<TranslatedFrameUnion>();
        *self.raw_bytecode_array.p().cast::<TranslatedFrameUnion_2>().m() =
            *other.raw_bytecode_array.p().cast::<TranslatedFrameUnion_2>();
        self.m().height = other.height;
        self.m().return_value_offset = other.return_value_offset;
        self.m().return_value_count = other.return_value_count;
        self.m().formal_parameter_count = other.formal_parameter_count;
        self.m().handle_state = other.handle_state;
        self.values.construct_move_small_vector_move::<{ INLINE_SIZE_8 }>(other.values.p());
        self.m().return_kind = other.return_kind;
        self.m().wasm_function_index = other.wasm_function_index;
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.values.destroy(); }
}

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
    pub position: Ptr<TranslatedValue>,
    pub input_index: i32,
}

impl TranslatedFrameIterator {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().input_index = self.input_index.wrapping_add(1);
        TranslatedFrame::advance_iterator(self.position.p());
        self.p()
    }

    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> Self {
        let original = Self::new(self.position, self.input_index);
        self.m().input_index = self.input_index.wrapping_add(1);
        TranslatedFrame::advance_iterator(self.position.p());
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
    pub unsafe fn deref(&self) -> Ptr<TranslatedValue> { self.position }

    #[inline]
    pub unsafe fn arrow_mut(&self) -> Ptr<TranslatedValue> { self.position }

    #[inline]
    pub unsafe fn arrow(self) -> Ptr<TranslatedValue> { self.position }

    #[inline]
    pub unsafe fn input_index(self) -> i32 { self.input_index }

    #[inline]
    pub unsafe fn new(position: Ptr<TranslatedValue>, input_index: i32) -> Self { Self { position, input_index } }
}

rt::leads!(TranslatedFrameIterator => TranslatedValue, |this| this.arrow());

/// Object references are stored as either raw pointers (before Handlify is
/// called) or handles (afterward).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TranslatedFrameUnion {
    pub raw_shared_info: Tagged<SharedFunctionInfo>,
}

impl TranslatedFrameUnion {
    #[inline(always)]
    pub unsafe fn shared_info(&self) -> Ptr<Handle_2<SharedFunctionInfo>> {
        Ptr::new(&raw const self.raw_shared_info as *mut Handle_2<SharedFunctionInfo>)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TranslatedFrameUnion_2 {
    pub raw_bytecode_array: Tagged<BytecodeArray>,
}

impl TranslatedFrameUnion_2 {
    #[inline(always)]
    pub unsafe fn bytecode_array(&self) -> Ptr<Handle_2<BytecodeArray>> {
        Ptr::new(&raw const self.raw_bytecode_array as *mut Handle_2<BytecodeArray>)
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
    pub unsafe fn kind(&self) -> TranslatedFrameKind { self.kind }

    #[inline]
    pub unsafe fn bytecode_offset(&self) -> BytecodeOffset { self.bytecode_offset }

    #[inline]
    pub unsafe fn shared_info(&self) -> DirectHandle<SharedFunctionInfo> {
        let _cmp = matches!(self.handle_state, HandleState::Handles);
        rt::check!(_cmp, v8_fatal, c"handle_state_ == kHandles");
        DirectHandle::from_handle(*self.shared_info_value())
    }

    #[inline]
    pub unsafe fn bytecode_array(&self) -> DirectHandle<BytecodeArray> {
        let _cmp = matches!(self.handle_state, HandleState::Handles);
        rt::check!(_cmp, v8_fatal, c"handle_state_ == kHandles");
        DirectHandle::from_handle(*self.bytecode_array_value())
    }

    /// TODO(jgruber): Simplify/clarify the semantics of this field. The name
    /// `height` is slightly misleading. Yes, this value is related to stack frame
    /// height, but must undergo additional mutations to arrive at the real stack
    /// frame height (e.g.: addition/subtraction of context, accumulator, fixed
    /// frame sizes, padding).
    #[inline]
    pub unsafe fn height(&self) -> u32 { self.height }

    #[inline]
    pub unsafe fn return_value_offset(&self) -> i32 { self.return_value_offset }

    #[inline]
    pub unsafe fn return_value_count(&self) -> i32 { self.return_value_count }

    #[inline]
    // DCHECK_EQ(kind(), InlinedExtraArguments);
    pub unsafe fn formal_parameter_count(&self) -> i32 { self.formal_parameter_count }

    #[inline]
    pub unsafe fn raw_shared_info(&self) -> Tagged<SharedFunctionInfo> {
        let _cmp = matches!(self.handle_state, HandleState::RawPointers);
        rt::check!(_cmp, v8_fatal, c"handle_state_ == kRawPointers");
        check!(!self.raw_shared_info.base.is_null(), c"!raw_shared_info_.is_null()");
        self.raw_shared_info
    }

    #[inline]
    pub unsafe fn raw_bytecode_array(&self) -> Tagged<BytecodeArray> {
        let _cmp = matches!(self.handle_state, HandleState::RawPointers);
        rt::check!(_cmp, v8_fatal, c"handle_state_ == kRawPointers");
        check!(!self.raw_bytecode_array.base.is_null(), c"!raw_bytecode_array_.is_null()");
        self.raw_bytecode_array
    }
}

impl TranslatedFrameIterator {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().position = other.position;
        self.m().input_index = other.input_index;
        self.p()
    }
}

impl TranslatedFrame {
    #[inline]
    pub unsafe fn begin(&self) -> TranslatedFrameIterator { TranslatedFrameIterator::new(self.values.begin_mut(), 0) }

    #[inline]
    pub unsafe fn end(&self) -> TranslatedFrameIterator { TranslatedFrameIterator::new(self.values.end_mut(), 0) }

    #[inline]
    pub unsafe fn front(&self) -> Ptr<TranslatedValue> { self.values.front() }

    /// Only for Kind == JSToWasmBuiltinContinuation
    #[inline]
    // DCHECK_EQ(kind(), JSToWasmBuiltinContinuation);
    pub unsafe fn wasm_call_return_kind(&self) -> optional_2<ValueKind> { self.return_kind }

    #[inline]
    // DCHECK_EQ(kind(), LiftoffFunction);
    pub unsafe fn wasm_function_index(&self) -> i32 { self.wasm_function_index }

    #[inline]
    pub unsafe fn construct(
        &self,
        kind: TranslatedFrameKind,
        raw_shared_info: Tagged<SharedFunctionInfo>,
        raw_bytecode_array: Tagged<BytecodeArray>,
        height: u32,
        return_value_offset: i32,
        return_value_count: i32,
    ) {
        self.m().kind = kind;
        self.m().bytecode_offset = BytecodeOffset::none();
        self.m().raw_shared_info = raw_shared_info;
        self.m().raw_bytecode_array = raw_bytecode_array;
        self.m().height = height;
        self.m().return_value_offset = return_value_offset;
        self.m().return_value_count = return_value_count;
        self.m().formal_parameter_count = -1;
        self.m().handle_state = HandleState::RawPointers;
        self.values.construct();
        self.m().return_kind = optional_2::<ValueKind>::new();
        self.m().wasm_function_index = -1;
    }

    #[inline]
    pub unsafe fn add(&self, value: Ptr<TranslatedValue>) { self.values.push_back(*value); }

    #[inline]
    pub unsafe fn value_at(&self, index: i32) -> Ptr<TranslatedValue> { self.values.index_mut(index as usize) }
}

impl rt::Destroy for TranslatedFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut TranslatedFrame) { TranslatedFrame::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationLiteralProvider {
    pub literals_on_heap: Tagged<DeoptimizationLiteralArray>,
    pub literals_off_heap: vector<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>,
}

impl DeoptimizationLiteralProvider {
    #[inline]
    // DCHECK(!literals_on_heap.is_null());
    pub unsafe fn get_on_heap_literals(&self) -> Tagged<DeoptimizationLiteralArray> { self.literals_on_heap }
}

impl rt::Destroy for DeoptimizationLiteralProvider {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeoptimizationLiteralProvider) { DeoptimizationLiteralProvider::destroy(&*this) }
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
    pub isolate: Ptr<Isolate>,
    pub stack_frame_pointer: usize,
    pub formal_parameter_count: u32,
    pub actual_argument_count: u32,
    pub object_positions: vector<ObjectPosition, allocator<ObjectPosition>>,
    pub feedback_vector_handle: Handle_2<FeedbackVector>,
    pub feedback_vector: Tagged<FeedbackVector>,
    pub feedback_slot: FeedbackSlot,
}

impl TranslatedState {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.object_positions.destroy();
        self.frames.destroy_2();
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
    pub unsafe fn construct(&self) {
        self.m().purpose = TranslatedStatePurpose::Deoptimization;
        self.frames.construct();
        self.m().isolate = Ptr::null();
        self.m().stack_frame_pointer = NULL_ADDRESS;
        self.m().object_positions = vector::<ObjectPosition, allocator<ObjectPosition>>::new();
        self.m().feedback_vector_handle = Handle_2::<FeedbackVector>::new();
        self.m().feedback_vector = <Tagged<FeedbackVector>>::new();
        self.m().feedback_slot = FeedbackSlot::new();
    }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<TranslatedFrame> { self.frames.begin_mut() }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<TranslatedFrame> { self.frames.end_mut() }

    #[inline]
    pub unsafe fn frames(&self) -> Ptr<SmallVector<TranslatedFrame, 3>> { self.frames.p() }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }
}

impl rt::Destroy for TranslatedState {
    #[inline(always)]
    unsafe fn destroy(this: *mut TranslatedState) { TranslatedState::destroy(&*this) }
}

/// Return kind encoding for a Wasm function returning void.
pub const NO_WASM_RETURN_KIND: i32 = -1;

/// TODO(jgruber): This duplicates decoding logic already present in
/// TranslatedState/TranslatedFrame. Deduplicate into one class, e.g. by basing
/// printing off TranslatedFrame.
pub unsafe fn deoptimization_frame_translation_print_single_opcode(
    os: Ptr<ostream>,
    opcode: TranslationOpcode,
    iterator: Ptr<DeoptimizationFrameTranslationIterator>,
    protected_literal_array: Tagged<ProtectedFixedArray>,
    literal_array: Tagged<DeoptimizationLiteralArray>,
) {
    rt::local!(converter = NameConverter::construct());
    match opcode {
        TranslationOpcode::BEGIN_WITH_FEEDBACK
        | TranslationOpcode::BEGIN_WITHOUT_FEEDBACK
        | TranslationOpcode::MATCH_PREVIOUS_TRANSLATION => {
            iterator.next_operand(); // Skip the lookback distance.
            let frame_count = iterator.next_operand();
            let jsframe_count = iterator.next_operand();
            print_str(
                print_str(print_str(os, c"{frame count=".p()).shl_i32(frame_count), c", js frame count=".p())
                    .shl_i32(jsframe_count),
                c"}".p(),
            );
        }
        TranslationOpcode::INTERPRETED_FRAME_WITH_RETURN | TranslationOpcode::INTERPRETED_FRAME_WITHOUT_RETURN => {
            let bytecode_offset = iterator.next_operand();
            let shared_info_id = iterator.next_operand();
            let bytecode_array_id = iterator.next_operand();
            let height = iterator.next_operand_unsigned();
            let mut return_value_offset: i32 = 0;
            let mut return_value_count: i32 = 0;
            if matches!(opcode, TranslationOpcode::INTERPRETED_FRAME_WITH_RETURN) {
                rt::dcheck!(translation_opcode_operand_count(opcode) == 6);
                return_value_offset = iterator.next_operand();
                return_value_count = iterator.next_operand();
                // DCHECK_EQ(translation_opcode_operand_count(opcode), 4);
            }
            let shared_info = literal_array.get(shared_info_id);
            let bytecode_array = protected_literal_array.get(bytecode_array_id as u32).base;
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_brief(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(os, c"{bytecode_offset=".p()).shl_i32(bytecode_offset),
                                            c", function=".p(),
                                        ),
                                        rt::scoped(
                                            cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(
                                                shared_info,
                                            )
                                            .debug_name_c_str(),
                                        )
                                        .0
                                        .get(),
                                    ),
                                    c", bytecode=".p(),
                                ),
                                Ptr::to(&mut Brief::new(bytecode_array.base)),
                            ),
                            c", height=".p(),
                        )
                        .shl_u32(height),
                        c", retval=@".p(),
                    )
                    .shl_i32(return_value_offset),
                    c"(#".p(),
                )
                .shl_i32(return_value_count),
                c")}".p(),
            );
        }
        TranslationOpcode::WASM_INLINED_INTO_JS_FRAME => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 3);
            let bailout_id = iterator.next_operand();
            let shared_info_id = iterator.next_operand();
            let shared_info = literal_array.get(shared_info_id);
            let height = iterator.next_operand_unsigned();
            print_str(
                print_str(
                    print_str(
                        print_str(print_str(os, c"{bailout_id=".p()).shl_i32(bailout_id), c", function=".p()),
                        rt::scoped(
                            cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(shared_info)
                                .debug_name_c_str(),
                        )
                        .0
                        .get(),
                    ),
                    c", height=".p(),
                )
                .shl_u32(height),
                c"}".p(),
            );
        }
        TranslationOpcode::CONSTRUCT_CREATE_STUB_FRAME => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 2);
            let shared_info_id = iterator.next_operand();
            let shared_info = literal_array.get(shared_info_id);
            let height = iterator.next_operand_unsigned();
            print_str(
                print_str(
                    print_str(
                        print_str(os, c"{construct create stub, function=".p()),
                        rt::scoped(
                            cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(shared_info)
                                .debug_name_c_str(),
                        )
                        .0
                        .get(),
                    ),
                    c", height=".p(),
                )
                .shl_u32(height),
                c"}".p(),
            );
        }
        TranslationOpcode::CONSTRUCT_INVOKE_STUB_FRAME => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let shared_info_id = iterator.next_operand();
            let shared_info = literal_array.get(shared_info_id);
            print_str(
                print_str(
                    print_str(os, c"{construct invoke stub, function=".p()),
                    rt::scoped(
                        cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(shared_info)
                            .debug_name_c_str(),
                    )
                    .0
                    .get(),
                ),
                c"}".p(),
            );
        }
        TranslationOpcode::BUILTIN_CONTINUATION_FRAME
        | TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_FRAME
        | TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 3);
            let bailout_id = iterator.next_operand();
            let shared_info_id = iterator.next_operand();
            let shared_info = literal_array.get(shared_info_id);
            let height = iterator.next_operand_unsigned();
            print_str(
                print_str(
                    print_str(
                        print_str(print_str(os, c"{bailout_id=".p()).shl_i32(bailout_id), c", function=".p()),
                        rt::scoped(
                            cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(shared_info)
                                .debug_name_c_str(),
                        )
                        .0
                        .get(),
                    ),
                    c", height=".p(),
                )
                .shl_u32(height),
                c"}".p(),
            );
        }
        TranslationOpcode::JS_TO_WASM_BUILTIN_CONTINUATION_FRAME => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 4);
            let bailout_id = iterator.next_operand();
            let shared_info_id = iterator.next_operand();
            let shared_info = literal_array.get(shared_info_id);
            let height = iterator.next_operand_unsigned();
            let wasm_return_type = iterator.next_operand();
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(print_str(os, c"{bailout_id=".p()).shl_i32(bailout_id), c", function=".p()),
                            rt::scoped(
                                cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(shared_info)
                                    .debug_name_c_str(),
                            )
                            .0
                            .get(),
                        ),
                        c", height=".p(),
                    )
                    .shl_u32(height),
                    c", wasm_return_type=".p(),
                )
                .shl_i32(wasm_return_type),
                c"}".p(),
            );
        }
        TranslationOpcode::LIFTOFF_FRAME => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 3);
            let bailout_id = iterator.next_operand();
            let height = iterator.next_operand_unsigned();
            let function_id = iterator.next_operand_unsigned();
            print_str(
                print_str(
                    print_str(print_str(os, c"{bailout_id=".p()).shl_i32(bailout_id), c", height=".p()).shl_u32(height),
                    c", function_id=".p(),
                )
                .shl_u32(function_id),
                c"}".p(),
            );
        }
        TranslationOpcode::INLINED_EXTRA_ARGUMENTS => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 3);
            let shared_info_id = iterator.next_operand();
            let shared_info = literal_array.get(shared_info_id);
            let height = iterator.next_operand_unsigned();
            let parameter_count = iterator.next_operand_unsigned();
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(os, c"{function=".p()),
                            rt::scoped(
                                cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(shared_info)
                                    .debug_name_c_str(),
                            )
                            .0
                            .get(),
                        ),
                        c", height=".p(),
                    )
                    .shl_u32(height),
                    c", parameter_count=".p(),
                )
                .shl_u32(parameter_count),
                c"}".p(),
            );
        }
        TranslationOpcode::REGISTER => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let reg_code = iterator.next_operand_unsigned() as i32;
            print_str(print_str(print_str(os, c"{input=".p()), converter.name_of_cpu_register(reg_code)), c"}".p());
        }
        TranslationOpcode::INT32_REGISTER => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let reg_code = iterator.next_operand_unsigned() as i32;
            print_str(
                print_str(print_str(os, c"{input=".p()), converter.name_of_cpu_register(reg_code)),
                c" (int32)}".p(),
            );
        }
        TranslationOpcode::INT32_REGISTER_WITH_OFFSET => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 2);
            let reg_code = iterator.next_operand_unsigned() as i32;
            let offset = iterator.next_operand();
            print_str(
                print_str(
                    print_str(print_str(os, c"{input=".p()), converter.name_of_cpu_register(reg_code)),
                    c" (int32), offset=".p(),
                )
                .shl_i32(offset),
                c"}".p(),
            );
        }
        TranslationOpcode::INT64_REGISTER => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let reg_code = iterator.next_operand_unsigned() as i32;
            print_str(
                print_str(print_str(os, c"{input=".p()), converter.name_of_cpu_register(reg_code)),
                c" (int64)}".p(),
            );
        }
        TranslationOpcode::SIGNED_BIGINT64_REGISTER => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let reg_code = iterator.next_operand_unsigned() as i32;
            print_str(
                print_str(print_str(os, c"{input=".p()), converter.name_of_cpu_register(reg_code)),
                c" (signed bigint64)}".p(),
            );
        }
        TranslationOpcode::UNSIGNED_BIGINT64_REGISTER => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let reg_code = iterator.next_operand_unsigned() as i32;
            print_str(
                print_str(print_str(os, c"{input=".p()), converter.name_of_cpu_register(reg_code)),
                c" (unsigned bigint64)}".p(),
            );
        }
        TranslationOpcode::UINT32_REGISTER => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let reg_code = iterator.next_operand_unsigned() as i32;
            print_str(
                print_str(print_str(os, c"{input=".p()), converter.name_of_cpu_register(reg_code)),
                c" (uint32)}".p(),
            );
        }
        TranslationOpcode::BOOL_REGISTER => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let reg_code = iterator.next_operand_unsigned() as i32;
            print_str(
                print_str(print_str(os, c"{input=".p()), converter.name_of_cpu_register(reg_code)),
                c" (bool)}".p(),
            );
        }
        TranslationOpcode::FLOAT_REGISTER => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let reg_code = iterator.next_operand_unsigned() as i32;
            print_str(
                print_xmm_register(print_str(os, c"{input=".p()), RegisterBase::from_code(reg_code as i8)),
                c"}".p(),
            );
        }
        TranslationOpcode::DOUBLE_REGISTER => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let reg_code = iterator.next_operand_unsigned() as i32;
            print_str(
                print_xmm_register(print_str(os, c"{input=".p()), RegisterBase::from_code(reg_code as i8)),
                c"}".p(),
            );
        }
        TranslationOpcode::HOLEY_DOUBLE_REGISTER => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let reg_code = iterator.next_operand_unsigned() as i32;
            print_str(
                print_xmm_register(print_str(os, c"{input=".p()), RegisterBase::from_code(reg_code as i8)),
                c" (holey)}".p(),
            );
        }
        TranslationOpcode::SIMD128_REGISTER => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let reg_code = iterator.next_operand_unsigned() as i32;
            print_str(
                print_xmm_register(print_str(os, c"{input=".p()), RegisterBase::from_code(reg_code as i8)),
                c" (Simd128)}".p(),
            );
        }
        TranslationOpcode::TAGGED_STACK_SLOT => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let input_slot_index = iterator.next_operand();
            print_str(print_str(os, c"{input=".p()).shl_i32(input_slot_index), c"}".p());
        }
        TranslationOpcode::INT32_STACK_SLOT => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let input_slot_index = iterator.next_operand();
            print_str(print_str(os, c"{input=".p()).shl_i32(input_slot_index), c" (int32)}".p());
        }
        TranslationOpcode::INT32_STACK_SLOT_WITH_OFFSET => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 2);
            let input_slot_index = iterator.next_operand();
            let offset = iterator.next_operand();
            print_str(
                print_str(print_str(os, c"{input=".p()).shl_i32(input_slot_index), c" (int32), offset=".p())
                    .shl_i32(offset),
                c"}".p(),
            );
        }
        TranslationOpcode::INT64_STACK_SLOT => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let input_slot_index = iterator.next_operand();
            print_str(print_str(os, c"{input=".p()).shl_i32(input_slot_index), c" (int64)}".p());
        }
        TranslationOpcode::SIGNED_BIGINT64_STACK_SLOT => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let input_slot_index = iterator.next_operand();
            print_str(print_str(os, c"{input=".p()).shl_i32(input_slot_index), c" (signed bigint64)}".p());
        }
        TranslationOpcode::UNSIGNED_BIGINT64_STACK_SLOT => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let input_slot_index = iterator.next_operand();
            print_str(print_str(os, c"{input=".p()).shl_i32(input_slot_index), c" (unsigned bigint64)}".p());
        }
        TranslationOpcode::UINT32_STACK_SLOT => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let input_slot_index = iterator.next_operand();
            print_str(print_str(os, c"{input=".p()).shl_i32(input_slot_index), c" (uint32)}".p());
        }
        TranslationOpcode::BOOL_STACK_SLOT => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let input_slot_index = iterator.next_operand();
            print_str(print_str(os, c"{input=".p()).shl_i32(input_slot_index), c" (bool)}".p());
        }
        TranslationOpcode::FLOAT_STACK_SLOT
        | TranslationOpcode::DOUBLE_STACK_SLOT
        | TranslationOpcode::SIMD128_STACK_SLOT => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let input_slot_index = iterator.next_operand();
            print_str(print_str(os, c"{input=".p()).shl_i32(input_slot_index), c"}".p());
        }
        TranslationOpcode::HOLEY_DOUBLE_STACK_SLOT => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let input_slot_index = iterator.next_operand();
            print_str(print_str(os, c"{input=".p()).shl_i32(input_slot_index), c" (holey)}".p());
        }
        TranslationOpcode::OPTIMIZED_OUT => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 0);
            print_str(os, c"{optimized_out}}".p());
        }
        TranslationOpcode::LITERAL => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let literal_index = iterator.next_operand();
            let literal_value = literal_array.get(literal_index);
            print_str(
                print_brief(
                    print_str(print_str(os, c"{literal_id=".p()).shl_i32(literal_index), c" (".p()),
                    Ptr::to(&mut Brief::new(literal_value.base)),
                ),
                c")}".p(),
            );
        }
        TranslationOpcode::DOUBLE_LITERAL | TranslationOpcode::HOLEY_DOUBLE_LITERAL => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 2);
            let low = iterator.next_operand_unsigned();
            let high = iterator.next_operand_unsigned();
            let value = Float64::from_bits(((high as usize) << 32) | low as usize);
            print_str(
                print_str(
                    print_str(
                        print_str(print_str(os, c"{double_literal=".p()).shl_f64(value.get_scalar()), c" (0x".p())
                            .shl_2(Some(hex_plain))
                            .shl_usize(value.get_bits())
                            .shl_2(Some(dec_plain)),
                        c")".p(),
                    ),
                    if matches!(opcode, TranslationOpcode::HOLEY_DOUBLE_LITERAL) {
                        c" (holey)".p()
                    } else {
                        Ptr::new(rt::EMPTY.as_ptr())
                    },
                ),
                c"}".p(),
            );
        }
        TranslationOpcode::DUPLICATED_OBJECT => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let object_index = iterator.next_operand();
            print_str(print_str(os, c"{object_index=".p()).shl_i32(object_index), c"}".p());
        }
        TranslationOpcode::ARGUMENTS_ELEMENTS => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let arguments_type = CreateArgumentsType::from_raw(iterator.next_operand() as u8);
            print_str(print_create_arguments_type(print_str(os, c"{arguments_type=".p()), arguments_type), c"}".p());
        }
        TranslationOpcode::ARGUMENTS_LENGTH => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 0);
            print_str(os, c"{arguments_length}".p());
        }
        TranslationOpcode::REST_LENGTH => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 0);
            print_str(os, c"{rest_length}".p());
        }
        TranslationOpcode::CAPTURED_OBJECT => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 1);
            let args_length = iterator.next_operand();
            print_str(print_str(os, c"{length=".p()).shl_i32(args_length), c"}".p());
        }
        TranslationOpcode::STRING_CONCAT => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 0);
            print_str(os, c"{string_concat}".p());
        }
        TranslationOpcode::UPDATE_FEEDBACK => {
            rt::dcheck!(translation_opcode_operand_count(opcode) == 2);
            let literal_index = iterator.next_operand();
            let slot = FeedbackSlot::with_id(iterator.next_operand());
            print_str(
                print_feedback_slot(
                    print_str(print_str(os, c"{feedback={vector_index=".p()).shl_i32(literal_index), c", slot=".p()),
                    slot,
                ),
                c"}}".p(),
            );
        }
    }
    print_str(os, c"\n".p());
}

impl TranslatedValue {
    pub unsafe fn new_deferred_object(container: Ptr<TranslatedState>, length: i32, object_index: i32) -> Self {
        let slot = Self::new(container, TranslatedValueKind::CapturedObject);
        *slot.materialization_info().m() = MaterializedObjectInfo { id: object_index, length };
        slot
    }

    pub unsafe fn new_duplicate_object(container: Ptr<TranslatedState>, id: i32) -> Self {
        let slot = Self::new(container, TranslatedValueKind::DuplicatedObject);
        *slot.materialization_info().m() = MaterializedObjectInfo { id, length: -1 };
        slot
    }

    pub unsafe fn new_string_concat(container: Ptr<TranslatedState>, id: i32) -> Self {
        let slot = Self::new(container, TranslatedValueKind::CapturedStringConcat);
        *slot.materialization_info().m() = MaterializedObjectInfo { id, length: -1 };
        slot
    }

    pub unsafe fn new_float(container: Ptr<TranslatedState>, value: Float32) -> Self {
        let slot = Self::new(container, TranslatedValueKind::Float);
        *slot.float_value_value().m() = value;
        slot
    }

    pub unsafe fn new_double(container: Ptr<TranslatedState>, value: Float64) -> Self {
        let slot = Self::new(container, TranslatedValueKind::Double);
        *slot.double_value_value().m() = value;
        slot
    }

    pub unsafe fn new_holey_double(container: Ptr<TranslatedState>, value: Float64) -> Self {
        let slot = Self::new(container, TranslatedValueKind::HoleyDouble);
        *slot.double_value_value().m() = value;
        slot
    }

    pub unsafe fn new_simd128(container: Ptr<TranslatedState>, value: Simd128) -> Self {
        let mut slot = Self::new(container, TranslatedValueKind::Simd128);
        slot.simd128_value = value;
        slot
    }

    pub unsafe fn new_int32(container: Ptr<TranslatedState>, value: i32) -> Self {
        let slot = Self::new(container, TranslatedValueKind::Int32);
        *slot.int32_value_value().m() = value;
        slot
    }

    pub unsafe fn new_int64(container: Ptr<TranslatedState>, value: isize) -> Self {
        let slot = Self::new(container, TranslatedValueKind::Int64);
        *slot.int64_value_value().m() = value;
        slot
    }

    pub unsafe fn new_int64_to_bigint(container: Ptr<TranslatedState>, value: isize) -> Self {
        let slot = Self::new(container, TranslatedValueKind::Int64ToBigInt);
        *slot.int64_value_value().m() = value;
        slot
    }

    pub unsafe fn new_uint64_to_bigint(container: Ptr<TranslatedState>, value: usize) -> Self {
        let slot = Self::new(container, TranslatedValueKind::Uint64ToBigInt);
        *slot.uint64_value_value().m() = value;
        slot
    }

    pub unsafe fn new_uint32(container: Ptr<TranslatedState>, value: u32) -> Self {
        let slot = Self::new(container, TranslatedValueKind::Uint32);
        *slot.uint32_value_value().m() = value;
        slot
    }

    pub unsafe fn new_uint64(container: Ptr<TranslatedState>, value: usize) -> Self {
        let slot = Self::new(container, TranslatedValueKind::Uint64);
        *slot.uint64_value_value().m() = value;
        slot
    }

    pub unsafe fn new_bool(container: Ptr<TranslatedState>, value: u32) -> Self {
        let slot = Self::new(container, TranslatedValueKind::BoolBit);
        *slot.uint32_value_value().m() = value;
        slot
    }

    pub unsafe fn new_tagged(container: Ptr<TranslatedState>, literal: TaggedObject) -> Self {
        let slot = Self::new(container, TranslatedValueKind::Tagged);
        *slot.raw_literal_value().m() = literal;
        slot
    }

    pub unsafe fn new_invalid(container: Ptr<TranslatedState>) -> Self {
        Self::new(container, TranslatedValueKind::Invalid)
    }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.container.isolate() }

    /// Checked accessors for the union members.
    // DCHECK_EQ(kTagged, kind());
    pub unsafe fn raw_literal(&self) -> TaggedObject { *self.raw_literal_value() }

    // DCHECK_EQ(kInt32, kind());
    pub unsafe fn int32_value(&self) -> i32 { *self.int32_value_value() }

    // DCHECK(kInt64 == kind() || Int64ToBigInt == kind());
    pub unsafe fn int64_value(&self) -> isize { *self.int64_value_value() }

    // DCHECK(Uint64ToBigInt == kind());
    pub unsafe fn uint64_value(&self) -> usize { *self.uint64_value_value() }

    // DCHECK(kind() == kUint32 || kind() == BoolBit);
    pub unsafe fn uint32_value(&self) -> u32 { *self.uint32_value_value() }

    // DCHECK_EQ(kFloat, kind());
    pub unsafe fn float_value(&self) -> Float32 { *self.float_value_value() }

    // DCHECK(kDouble == kind() || HoleyDouble == kind());
    pub unsafe fn double_value(&self) -> Float64 { *self.double_value_value() }

    pub unsafe fn simd_value(&self) -> Simd128 {
        let _cmp = matches!(self.kind(), TranslatedValueKind::Simd128);
        rt::check!(_cmp, v8_fatal, c"kind() == kSimd128");
        self.simd128_value
    }

    // DCHECK(is_captured_object());
    pub unsafe fn object_length(&self) -> i32 { self.materialization_info().length }

    // DCHECK(is_captured_object() || kind() == DuplicatedObject || kind() == CapturedStringConcat);
    pub unsafe fn object_index(&self) -> i32 { self.materialization_info().id }

    /// Allocation-free getter of the value.
    /// Returns ReadOnlyRoots::arguments_marker() if allocation would be necessary
    /// to get the value. In the case of numbers, returns a Smi if possible.
    pub unsafe fn get_raw_value(&self) -> TaggedObject {
        // If we have a value, return it.
        if matches!(self.materialization_state(), MaterializationState::Finished) {
            let mut smi: i32 = 0;
            if is_heap_number_heap_object(self.storage.deref_heap_object())
                && double_to_smi_integer(
                    Object::number_value_object(TaggedObject::from_tagged_impl(self.storage.deref_heap_object().base)),
                    smi.p(),
                )
            {
                return TaggedObject::from_tagged_impl(Smi::from_int(smi).base);
            }
            return TaggedObject::from_tagged_impl(self.storage.deref_heap_object().base);
        }
        // Otherwise, do a best effort to get the value without allocation.
        let on = self.kind();
        match on {
            TranslatedValueKind::Tagged => return self.raw_literal(),
            TranslatedValueKind::Int32 => {
                let is_smi = Smi::is_valid(self.int32_value());
                if is_smi {
                    return TaggedObject::from_tagged_impl(Smi::from_int(self.int32_value()).base);
                }
            }
            TranslatedValueKind::Int64 => {
                let is_smi =
                    self.int64_value() >= Smi::MIN_VALUE as isize && self.int64_value() <= Smi::MAX_VALUE as isize;
                if is_smi {
                    return TaggedObject::from_tagged_impl(Smi::from_intptr(self.int64_value()).base);
                }
            }
            TranslatedValueKind::Int64ToBigInt => {
                // Return the arguments marker.
            }
            TranslatedValueKind::Uint32 => {
                let is_smi = self.uint32_value() as usize <= Smi::MAX_VALUE as usize;
                if is_smi {
                    return TaggedObject::from_tagged_impl(Smi::from_int(self.uint32_value() as i32).base);
                }
            }
            TranslatedValueKind::BoolBit => {
                if self.uint32_value() == 0 {
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(self.isolate()).false_value().base.base.base,
                    );
                } else {
                    check_eq!(1, self.uint32_value(), c"1U == uint32_value()");
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(self.isolate()).true_value().base.base.base,
                    );
                }
            }
            TranslatedValueKind::Float => {
                let mut smi: i32 = 0;
                if double_to_smi_integer(self.float_value().get_scalar() as f64, smi.p()) {
                    return TaggedObject::from_tagged_impl(Smi::from_int(smi).base);
                }
            }
            TranslatedValueKind::HoleyDouble | TranslatedValueKind::Double => {
                if on == TranslatedValueKind::HoleyDouble {
                    // V8_ENABLE_UNDEFINED_DOUBLE
                    if self.double_value().is_hole_nan() || self.double_value().is_undefined_nan() {
                        // Hole NaNs and undefined NaNs that made it to here represent the
                        // undefined value.
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base.base,
                        );
                    }
                }
                let mut smi: i32 = 0;
                if double_to_smi_integer(self.double_value().get_scalar(), smi.p()) {
                    return TaggedObject::from_tagged_impl(Smi::from_int(smi).base);
                }
            }
            _ => {}
        }
        // If we could not get the value without allocation, return the arguments
        // marker.
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(self.isolate()).arguments_marker().base.base.base)
    }

    pub unsafe fn set_initialized_storage(&self, storage: Handle_2<HeapObject>) {
        rt::dcheck!(matches!(self.materialization_state(), MaterializationState::Uninitialized));
        self.m().storage = storage;
        self.m().materialization_state = MaterializationState::Finished;
    }

    /// Returns the value, possibly materializing it first (and the whole subgraph
    /// reachable from this value). In the case of numbers, returns a Smi if
    /// possible.
    pub unsafe fn get_value(&self) -> Handle<Object> {
        let value = Handle::<Object>::with_object_object(self.get_raw_value(), self.isolate());
        if matches!(self.materialization_state(), MaterializationState::Finished) {
            return value;
        }
        if is_smi_object(value.deref_object()) {
            // Even though stored as a Smi, this number might instead be needed as a
            // HeapNumber when materializing a JSObject with a field of HeapObject
            // representation. Since we don't have this information available here, we
            // just always allocate a HeapNumber and later extract the Smi again if we
            // don't need a HeapObject.
            self.set_initialized_storage(Handle_2::from_handle(
                self.isolate().factory().new_heap_number_young(Object::number_value_object(value.deref_object())),
            ));
            return value;
        }
        if value.deref_object().ne(ReadOnlyRoots::from_isolate(self.isolate()).arguments_marker().base.base.base) {
            self.set_initialized_storage(cast::<HeapObject, Object, _, _>(value));
            return Handle::from_handle(self.storage);
        }
        // Otherwise we have to materialize.

        if self.is_captured_object() || matches!(self.kind(), TranslatedValueKind::DuplicatedObject) {
            // We need to materialize the object (or possibly even object graphs).
            // To make the object verifier happy, we materialize in two steps.

            // 1. Allocate storage for reachable objects. This makes sure that for
            //    each object we have allocated space on heap. The space will be
            //    a byte array that will be later initialized, or a fully
            //    initialized object if it is safe to allocate one that will
            //    pass the verifier.
            self.container.ensure_object_allocated_at(self.p());
            // 2. Initialize the objects. If we have allocated only byte arrays
            //    for some objects, we now overwrite the byte arrays with the
            //    correct object fields. Note that this phase does not allocate
            //    any new objects, so it does not trigger the object verifier.
            return Handle::from_handle(self.container.initialize_object_at(self.p()));
        }
        if matches!(self.kind(), TranslatedValueKind::CapturedStringConcat) {
            // We need to materialize the string concatenation.
            return Handle::from_handle(self.container.resolve_string_concat(self.p()));
        }
        let mut number: f64 = 0.0;
        let heap_object: Handle_2<HeapObject> =
            match self.kind() {
                TranslatedValueKind::Int32 => {
                    number = self.int32_value() as f64;
                    Handle_2::<HeapObject>::from_handle(self.isolate().factory().new_heap_number_young(number))
                }
                TranslatedValueKind::Int64 => {
                    number = self.int64_value() as f64;
                    Handle_2::<HeapObject>::from_handle(self.isolate().factory().new_heap_number_young(number))
                }
                TranslatedValueKind::Int64ToBigInt => Handle_2::<HeapObject>::from_handle(BigInt::from_int64_isolate(
                    self.isolate(),
                    self.int64_value(),
                    AllocationType::Young,
                )),
                TranslatedValueKind::Uint64ToBigInt => Handle_2::<HeapObject>::from_handle(
                    BigInt::from_uint64_isolate(self.isolate(), self.uint64_value(), AllocationType::Young),
                ),
                TranslatedValueKind::Uint32 => {
                    number = self.uint32_value() as f64;
                    Handle_2::<HeapObject>::from_handle(self.isolate().factory().new_heap_number_young(number))
                }
                TranslatedValueKind::Float => {
                    number = self.float_value().get_scalar() as f64;
                    Handle_2::<HeapObject>::from_handle(self.isolate().factory().new_heap_number_young(number))
                }
                TranslatedValueKind::Double | TranslatedValueKind::HoleyDouble => {
                    if self.double_value().is_nan() {
                        number = f64::NAN;
                    } else {
                        number = self.double_value().get_scalar();
                    }
                    Handle_2::<HeapObject>::from_handle(self.isolate().factory().new_heap_number_young(number))
                }
                _ => unreachable!(),
            };
        rt::dcheck!(
            !is_smi_double(number)
                || matches!(self.kind(), TranslatedValueKind::Int64ToBigInt)
                || matches!(self.kind(), TranslatedValueKind::Uint64ToBigInt)
        );
        self.set_initialized_storage(heap_object);
        Handle::from_handle(self.storage)
    }

    pub unsafe fn get_double_value(&self) -> Float64 {
        match self.kind() {
            TranslatedValueKind::Double | TranslatedValueKind::HoleyDouble => self.double_value(),
            TranslatedValueKind::Float => Float64::from_maybe_nan(self.float_value().get_scalar() as f64),
            TranslatedValueKind::Int32 => Float64::with_value(self.int32_value() as f64),
            TranslatedValueKind::Uint32 => Float64::with_value(self.uint32_value() as f64),
            _ => {
                // DCHECK(!v8_flags.turbolev);
                let value = DirectHandle::<Object, Handle<Object>>::from_handle(self.get_value());
                if is_number(value.deref_object()) {
                    Float64::from_maybe_nan(Object::number_value_object(value.deref_object()))
                } else if value.is_identical_to_2(self.isolate().factory().undefined_value()) {
                    Float64::undefined_nan()
                } else {
                    check!(
                        value.is_identical_to_2(self.isolate().factory().the_hole_value()),
                        c"value.is_identical_to(isolate()->factory()->the_hole_value())"
                    );
                    Float64::hole_nan()
                }
            }
        }
    }

    pub unsafe fn is_materialized_object(&self) -> bool {
        match self.kind() {
            TranslatedValueKind::CapturedObject
            | TranslatedValueKind::UniqueCapturedObject
            | TranslatedValueKind::DuplicatedObject
            | TranslatedValueKind::CapturedStringConcat => true,
            _ => false,
        }
    }

    pub unsafe fn is_materializable_by_debugger(&self) -> bool {
        // At the moment, we only allow materialization of doubles.
        matches!(self.kind(), TranslatedValueKind::Double) || matches!(self.kind(), TranslatedValueKind::HoleyDouble)
    }

    pub unsafe fn get_children_count(&self) -> i32 {
        if self.is_captured_object() {
            self.object_length()
        } else if matches!(self.kind(), TranslatedValueKind::CapturedStringConcat) {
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
        read_unaligned_value_2(fp.wrapping_add(slot_offset as usize))
    }
}

impl TranslatedValue {
    pub unsafe fn handlify(&self) {
        if matches!(self.kind(), TranslatedValueKind::Tagged) && is_heap_object(self.raw_literal()) {
            self.set_initialized_storage(Handle_2::<HeapObject>::with_object_heap_object(
                cast::<HeapObject, Object, _, _>(self.raw_literal()),
                self.isolate(),
            ));
            *self.raw_literal_value().m() = TaggedObject::new();
        }
    }
}

impl TranslatedFrame {
    /// Constructor static methods.
    pub unsafe fn unoptimized_js_frame(
        ret: Ptr<Self>,
        bytecode_offset: BytecodeOffset,
        shared_info: Tagged<SharedFunctionInfo>,
        bytecode_array: Tagged<BytecodeArray>,
        height: u32,
        return_value_offset: i32,
        return_value_count: i32,
    ) {
        ret.construct(
            TranslatedFrameKind::UnoptimizedFunction,
            shared_info,
            bytecode_array,
            height,
            return_value_offset,
            return_value_count,
        );
        let _frame = rt::guard(ret);
        ret.m().bytecode_offset = bytecode_offset;
        core::mem::forget(_frame);
    }

    pub unsafe fn inlined_extra_arguments(
        ret: Ptr<Self>,
        shared_info: Tagged<SharedFunctionInfo>,
        height: u32,
        formal_parameter_count: u32,
    ) {
        ret.construct(TranslatedFrameKind::InlinedExtraArguments, shared_info, Tagged::new(), height, 0, 0);
        let _frame = rt::guard(ret);
        ret.m().formal_parameter_count = formal_parameter_count as i32;
        core::mem::forget(_frame);
    }

    pub unsafe fn construct_create_stub_frame(ret: Ptr<Self>, shared_info: Tagged<SharedFunctionInfo>, height: u32) {
        ret.construct(TranslatedFrameKind::ConstructCreateStub, shared_info, Tagged::new(), height, 0, 0);
    }

    pub unsafe fn construct_invoke_stub_frame(ret: Ptr<Self>, shared_info: Tagged<SharedFunctionInfo>) {
        ret.construct(TranslatedFrameKind::ConstructInvokeStub, shared_info, Tagged::new(), 0, 0, 0);
    }

    pub unsafe fn builtin_continuation_frame(
        ret: Ptr<Self>,
        bytecode_offset: BytecodeOffset,
        shared_info: Tagged<SharedFunctionInfo>,
        height: u32,
    ) {
        ret.construct(TranslatedFrameKind::BuiltinContinuation, shared_info, Tagged::new(), height, 0, 0);
        let _frame = rt::guard(ret);
        ret.m().bytecode_offset = bytecode_offset;
        core::mem::forget(_frame);
    }

    pub unsafe fn wasm_inlined_into_js_frame(
        ret: Ptr<Self>,
        bytecode_offset: BytecodeOffset,
        shared_info: Tagged<SharedFunctionInfo>,
        height: u32,
    ) {
        ret.construct(TranslatedFrameKind::WasmInlinedIntoJS, shared_info, Tagged::new(), height, 0, 0);
        let _frame = rt::guard(ret);
        ret.m().bytecode_offset = bytecode_offset;
        core::mem::forget(_frame);
    }

    pub unsafe fn js_to_wasm_builtin_continuation_frame(
        ret: Ptr<Self>,
        bytecode_offset: BytecodeOffset,
        shared_info: Tagged<SharedFunctionInfo>,
        height: u32,
        return_kind: optional_2<ValueKind>,
    ) {
        ret.construct(TranslatedFrameKind::JSToWasmBuiltinContinuation, shared_info, Tagged::new(), height, 0, 0);
        let _frame = rt::guard(ret);
        ret.m().bytecode_offset = bytecode_offset;
        ret.m().return_kind = return_kind;
        core::mem::forget(_frame);
    }

    pub unsafe fn liftoff_frame(ret: Ptr<Self>, bytecode_offset: BytecodeOffset, height: u32, function_index: u32) {
        // WebAssembly functions do not have a SharedFunctionInfo on the stack.
        // The deoptimizer has to recover the function-specific data based on the PC.
        let shared_info = <Tagged<SharedFunctionInfo>>::new();
        ret.construct(TranslatedFrameKind::LiftoffFunction, shared_info, Tagged::new(), height, 0, 0);
        let _frame = rt::guard(ret);
        ret.m().bytecode_offset = bytecode_offset;
        ret.m().wasm_function_index = function_index as i32;
        core::mem::forget(_frame);
    }

    pub unsafe fn java_script_builtin_continuation_frame(
        ret: Ptr<Self>,
        bytecode_offset: BytecodeOffset,
        shared_info: Tagged<SharedFunctionInfo>,
        height: u32,
    ) {
        ret.construct(TranslatedFrameKind::JavaScriptBuiltinContinuation, shared_info, Tagged::new(), height, 0, 0);
        let _frame = rt::guard(ret);
        ret.m().bytecode_offset = bytecode_offset;
        core::mem::forget(_frame);
    }

    pub unsafe fn java_script_builtin_continuation_with_catch_frame(
        ret: Ptr<Self>,
        bytecode_offset: BytecodeOffset,
        shared_info: Tagged<SharedFunctionInfo>,
        height: u32,
    ) {
        ret.construct(
            TranslatedFrameKind::JavaScriptBuiltinContinuationWithCatch,
            shared_info,
            Tagged::new(),
            height,
            0,
            0,
        );
        let _frame = rt::guard(ret);
        ret.m().bytecode_offset = bytecode_offset;
        core::mem::forget(_frame);
    }

    pub unsafe fn get_value_count(&self) -> i32 {
        // The function is added to all frame state descriptors in
        // InstructionSelector::add_inputs_to_frame_state_descriptor.
        match self.kind() {
            TranslatedFrameKind::UnoptimizedFunction => {
                let parameter_count = self.raw_bytecode_array.parameter_count() as i32;
                (self.height() as i32)
                    .wrapping_add(parameter_count)
                    .wrapping_add(THE_CONTEXT)
                    .wrapping_add(THE_FUNCTION)
                    .wrapping_add(THE_ACCUMULATOR)
            }
            TranslatedFrameKind::InlinedExtraArguments => (self.height() as i32).wrapping_add(THE_FUNCTION),
            TranslatedFrameKind::ConstructCreateStub
            | TranslatedFrameKind::ConstructInvokeStub
            | TranslatedFrameKind::BuiltinContinuation
            | TranslatedFrameKind::JSToWasmBuiltinContinuation
            | TranslatedFrameKind::JavaScriptBuiltinContinuation
            | TranslatedFrameKind::JavaScriptBuiltinContinuationWithCatch => {
                (self.height() as i32).wrapping_add(GET_VALUE_COUNT_THE_CONTEXT).wrapping_add(THE_FUNCTION)
            }
            TranslatedFrameKind::WasmInlinedIntoJS => (self.height() as i32)
                .wrapping_add(TRANSLATED_FRAME_GET_VALUE_COUNT_THE_CONTEXT)
                .wrapping_add(THE_FUNCTION),
            TranslatedFrameKind::LiftoffFunction => self.height() as i32,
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
    pub unsafe fn handlify(&self, isolate: Ptr<Isolate>) {
        let _cmp = matches!(self.handle_state, HandleState::RawPointers);
        rt::check!(_cmp, v8_fatal, c"handle_state_ == kRawPointers");
        if !self.raw_shared_info.base.is_null() {
            *self.shared_info_value().m() = handle(self.raw_shared_info, isolate);
        }
        if !self.raw_bytecode_array.base.is_null() {
            *self.bytecode_array_value().m() = handle(self.raw_bytecode_array, isolate);
        }
        for value in rt::each(self.values.begin_mut(), self.values.end_mut()) {
            value.handlify();
        }
        self.m().handle_state = HandleState::Handles;
    }

    /// Returns the active (potentially debug) BytecodeArray associated with this
    /// frame's SharedFunctionInfo after verifying that the frame's original
    /// BytecodeArray is consistent with it.
    pub unsafe fn get_active_bytecode_array(&self, isolate: Ptr<Isolate>) -> Tagged<BytecodeArray> {
        let bytecodes = self.raw_shared_info().get_bytecode_arrays(isolate);
        let _cmp = cmp_eq_impl_5(bytecodes.original().read_unaligned(), self.raw_bytecode_array());
        rt::check!(_cmp, v8_fatal, c"bytecodes.original == raw_bytecode_array()");
        bytecodes.active().read_unaligned()
    }
}

impl DeoptimizationLiteralProvider {
    pub unsafe fn construct(&self, literal_array: Tagged<DeoptimizationLiteralArray>) {
        self.m().literals_on_heap = literal_array;
        self.m().literals_off_heap = vector::<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>::new();
    }

    pub unsafe fn construct_from_deoptimization_literal(
        &self,
        literals: Ptr<vector<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>>,
    ) {
        self.m().literals_on_heap = <Tagged<DeoptimizationLiteralArray>>::new();
        self.m().literals_off_heap = vector::new_move(literals);
    }

    pub unsafe fn destroy(&self) { self.literals_off_heap.destroy(); }

    pub unsafe fn get(&self, container: Ptr<TranslatedState>, literal_index: i32) -> TranslatedValue {
        if !self.literals_on_heap.base.is_null() {
            return TranslatedValue::new_tagged(container, self.literals_on_heap.get(literal_index));
        }
        check_3!(V8_FLAGS.wasm_deopt, c"v8_flags.wasm_deopt");
        check_lt_2!(literal_index, self.literals_off_heap.size(), c"literal_index < literals_off_heap_.size()");
        let literal = self.literals_off_heap.index(literal_index as usize);
        match literal.kind() {
            DeoptimizationLiteralKind::WasmInt32 => TranslatedValue::new_int32(container, literal.get_int32()),
            DeoptimizationLiteralKind::SignedBigInt64 => TranslatedValue::new_int64(container, literal.get_int64()),
            DeoptimizationLiteralKind::WasmFloat32 => TranslatedValue::new_float(container, literal.get_float32()),
            DeoptimizationLiteralKind::WasmFloat64 => TranslatedValue::new_double(container, literal.get_float64()),
            DeoptimizationLiteralKind::WasmI31Ref => {
                TranslatedValue::new_tagged(container, TaggedObject::from_tagged_impl(literal.get_smi().base))
            }
            _ => unimplemented!(),
        }
    }
}

impl TranslatedState {
    pub unsafe fn create_next_translated_frame(
        &self,
        ret: Ptr<TranslatedFrame>,
        iterator: Ptr<DeoptTranslationIterator>,
        protected_literal_array: Tagged<ProtectedFixedArray>,
        literal_array: Ptr<DeoptimizationLiteralProvider>,
        fp: usize,
        trace_file: Ptr<IOFILE>,
    ) {
        let opcode = iterator.next_opcode();
        match opcode {
            TranslationOpcode::INTERPRETED_FRAME_WITH_RETURN | TranslationOpcode::INTERPRETED_FRAME_WITHOUT_RETURN => {
                let bytecode_offset = BytecodeOffset::new(iterator.next_operand());
                let shared_info = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(
                    literal_array.get_on_heap_literals().get(iterator.next_operand()),
                );
                let bytecode_array = sbx_cast_union::<BytecodeArray, _, _, _, CastTraitsBytecodeArray>(
                    protected_literal_array.get(iterator.next_operand() as u32),
                );
                let height = iterator.next_operand_unsigned();
                let mut return_value_offset: i32 = 0;
                let mut return_value_count: i32 = 0;
                if matches!(opcode, TranslationOpcode::INTERPRETED_FRAME_WITH_RETURN) {
                    return_value_offset = iterator.next_operand();
                    return_value_count = iterator.next_operand();
                }
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, name = shared_info.debug_name_c_str());
                    printf_io_file(trace_file, c"  reading input frame %s".p(), rt::va!(name.get()));
                    let arg_count = bytecode_array.parameter_count() as i32;
                    printf_io_file(
                        trace_file,
                        c" => bytecode_offset=%d, args=%d, height=%u, retval=%i(#%i); inputs:\n".p(),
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
                let shared_info = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(
                    literal_array.get_on_heap_literals().get(iterator.next_operand()),
                );
                let height = iterator.next_operand_unsigned();
                let parameter_count = iterator.next_operand_unsigned();
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, name = shared_info.debug_name_c_str());
                    printf_io_file(trace_file, c"  reading inlined arguments frame %s".p(), rt::va!(name.get()));
                    printf_io_file(
                        trace_file,
                        c" => height=%u, parameter_count=%u; inputs:\n".p(),
                        rt::va!(height, parameter_count),
                    );
                }
                TranslatedFrame::inlined_extra_arguments(ret, shared_info, height, parameter_count);
                return;
            }
            TranslationOpcode::CONSTRUCT_CREATE_STUB_FRAME => {
                let shared_info = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(
                    literal_array.get_on_heap_literals().get(iterator.next_operand()),
                );
                let height = iterator.next_operand_unsigned();
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, name = shared_info.debug_name_c_str());
                    printf_io_file(
                        trace_file,
                        c"  reading construct create stub frame %s => height = %d; inputs:\n".p(),
                        rt::va!(name.get(), height),
                    );
                }
                TranslatedFrame::construct_create_stub_frame(ret, shared_info, height);
                return;
            }
            TranslationOpcode::CONSTRUCT_INVOKE_STUB_FRAME => {
                let shared_info = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(
                    literal_array.get_on_heap_literals().get(iterator.next_operand()),
                );
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, name = shared_info.debug_name_c_str());
                    printf_io_file(
                        trace_file,
                        c"  reading construct invoke stub frame %s, inputs:\n".p(),
                        rt::va!(name.get()),
                    );
                }
                TranslatedFrame::construct_invoke_stub_frame(ret, shared_info);
                return;
            }
            TranslationOpcode::BUILTIN_CONTINUATION_FRAME => {
                let bytecode_offset = BytecodeOffset::new(iterator.next_operand());
                let shared_info = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(
                    literal_array.get_on_heap_literals().get(iterator.next_operand()),
                );
                let height = iterator.next_operand_unsigned();
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, name = shared_info.debug_name_c_str());
                    printf_io_file(trace_file, c"  reading builtin continuation frame %s".p(), rt::va!(name.get()));
                    printf_io_file(
                        trace_file,
                        c" => bytecode_offset=%d, height=%u; inputs:\n".p(),
                        rt::va!(bytecode_offset.to_int(), height),
                    );
                }
                TranslatedFrame::builtin_continuation_frame(ret, bytecode_offset, shared_info, height);
                return;
            }
            TranslationOpcode::WASM_INLINED_INTO_JS_FRAME => {
                let bailout_id = BytecodeOffset::new(iterator.next_operand());
                let shared_info = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(
                    literal_array.get_on_heap_literals().get(iterator.next_operand()),
                );
                let height = iterator.next_operand_unsigned();
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, name = shared_info.debug_name_c_str());
                    printf_io_file(trace_file, c"  reading Wasm inlined into JS frame %s".p(), rt::va!(name.get()));
                    printf_io_file(
                        trace_file,
                        c" => bailout_id=%d, height=%u ; inputs:\n".p(),
                        rt::va!(bailout_id.to_int(), height),
                    );
                }
                TranslatedFrame::wasm_inlined_into_js_frame(ret, bailout_id, shared_info, height);
                return;
            }
            TranslationOpcode::JS_TO_WASM_BUILTIN_CONTINUATION_FRAME => {
                let bailout_id = BytecodeOffset::new(iterator.next_operand());
                let shared_info = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(
                    literal_array.get_on_heap_literals().get(iterator.next_operand()),
                );
                let height = iterator.next_operand_unsigned();
                let return_kind_code = iterator.next_operand();
                let mut return_kind = optional_2::<ValueKind>::new();
                if return_kind_code != NO_WASM_RETURN_KIND {
                    return_kind = optional_2::from_value(ValueKind::from_raw(return_kind_code as u8));
                }
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, name = shared_info.debug_name_c_str());
                    printf_io_file(
                        trace_file,
                        c"  reading JS to Wasm builtin continuation frame %s".p(),
                        rt::va!(name.get()),
                    );
                    printf_io_file(
                        trace_file,
                        c" => bailout_id=%d, height=%u return_type=%d; inputs:\n".p(),
                        rt::va!(
                            bailout_id.to_int(),
                            height,
                            if return_kind.has_value() { *return_kind.value_mut() as i32 } else { -1i32 }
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
                let bailout_id = BytecodeOffset::new(iterator.next_operand());
                let height = iterator.next_operand_unsigned();
                let function_id = iterator.next_operand_unsigned();
                if !trace_file.is_null() {
                    printf_io_file(trace_file, c"  reading input for liftoff frame".p(), rt::va!());
                    printf_io_file(
                        trace_file,
                        c" => bailout_id=%d, height=%u, function_id=%u ; inputs:\n".p(),
                        rt::va!(bailout_id.to_int(), height, function_id),
                    );
                }
                TranslatedFrame::liftoff_frame(ret, bailout_id, height, function_id);
                return;
            }
            TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_FRAME => {
                let bytecode_offset = BytecodeOffset::new(iterator.next_operand());
                let shared_info = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(
                    literal_array.get_on_heap_literals().get(iterator.next_operand()),
                );
                let height = iterator.next_operand_unsigned();
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, name = shared_info.debug_name_c_str());
                    printf_io_file(
                        trace_file,
                        c"  reading JavaScript builtin continuation frame %s".p(),
                        rt::va!(name.get()),
                    );
                    printf_io_file(
                        trace_file,
                        c" => bytecode_offset=%d, height=%u; inputs:\n".p(),
                        rt::va!(bytecode_offset.to_int(), height),
                    );
                }
                TranslatedFrame::java_script_builtin_continuation_frame(ret, bytecode_offset, shared_info, height);
                return;
            }
            TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME => {
                let bytecode_offset = BytecodeOffset::new(iterator.next_operand());
                let shared_info = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(
                    literal_array.get_on_heap_literals().get(iterator.next_operand()),
                );
                let height = iterator.next_operand_unsigned();
                if !trace_file.is_null() {
                    rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, name = shared_info.debug_name_c_str());
                    printf_io_file(
                        trace_file,
                        c"  reading JavaScript builtin continuation frame with catch %s".p(),
                        rt::va!(name.get()),
                    );
                    printf_io_file(
                        trace_file,
                        c" => bytecode_offset=%d, height=%u; inputs:\n".p(),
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
            | TranslationOpcode::INT32_REGISTER_WITH_OFFSET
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
            | TranslationOpcode::INT32_STACK_SLOT_WITH_OFFSET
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
    pub unsafe fn advance_iterator(iter: Ptr<Ptr<TranslatedValue>>) {
        let mut values_to_skip: i32 = 1;
        while values_to_skip > 0 {
            // Consume the current element.
            values_to_skip -= 1;
            // Add all the children.
            values_to_skip = values_to_skip.wrapping_add((*iter).get_children_count());
            *iter.m() = (*iter).add(1);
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
        &self,
        frame_index: i32,
        input_frame_pointer: usize,
        type_: CreateArgumentsType,
        trace_file: Ptr<IOFILE>,
    ) {
        let frame = self.frames.index_mut(frame_index as usize);
        let length: u32 = if matches!(type_, CreateArgumentsType::RestParameter) {
            if self.actual_argument_count > self.formal_parameter_count {
                self.actual_argument_count.wrapping_sub(self.formal_parameter_count)
            } else {
                0
            }
        } else {
            self.actual_argument_count
        };
        let object_index = self.object_positions.size() as i32;
        let value_index = frame.values.size() as i32;
        if !trace_file.is_null() {
            printf_io_file(
                trace_file,
                c"arguments elements object #%d (type = %d, length = %d)".p(),
                rt::va!(object_index, type_ as i32, length),
            );
        }
        self.object_positions.push_back_move(ObjectPosition { frame_index, value_index });
        (*frame).add(Ptr::to(&mut TranslatedValue::new_deferred_object(
            self.p(),
            (length as i32).wrapping_add(FixedArray::offset_of_data_start_fixed_array() / TAGGED_SIZE),
            object_index,
        )));
        let roots = ReadOnlyRoots::from_isolate(self.isolate);
        (*frame).add(Ptr::to(&mut TranslatedValue::new_tagged(
            self.p(),
            TaggedObject::from_tagged_impl(roots.fixed_array_map().base.base.base),
        )));
        (*frame).add(Ptr::to(&mut TranslatedValue::new_uint32(self.p(), length)));
        let mut number_of_holes: u32 = 0;
        if matches!(type_, CreateArgumentsType::MappedArguments) {
            // If the actual number of arguments is less than the number of formal
            // parameters, we have fewer holes to fill to not overshoot the length.
            number_of_holes = self.formal_parameter_count.min(length);
        }
        for _ in 0..number_of_holes {
            (*frame).add(Ptr::to(&mut TranslatedValue::new_tagged(
                self.p(),
                TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
            )));
        }
        let argc = length.wrapping_sub(number_of_holes);
        let mut start_index = number_of_holes;
        if matches!(type_, CreateArgumentsType::RestParameter) {
            start_index = self.formal_parameter_count;
        }
        for i in 0..argc {
            // Skip the receiver.
            let offset = i.wrapping_add(start_index).wrapping_add(1);
            let arguments_frame: usize =
                if offset > self.formal_parameter_count { self.stack_frame_pointer } else { input_frame_pointer };
            let argument_slot = arguments_frame
                .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                .wrapping_add(offset.wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize);
            (*frame).add(Ptr::to(&mut TranslatedValue::new_tagged(
                self.p(),
                FullObjectSlot::with_ptr(argument_slot).deref(),
            )));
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
        &self,
        frame_index: i32,
        iterator: Ptr<DeoptTranslationIterator>,
        literal_array: Ptr<DeoptimizationLiteralProvider>,
        fp: usize,
        registers: Ptr<RegisterValues>,
        trace_file: Ptr<IOFILE>,
    ) -> i32 {
        rt::local!(converter = NameConverter::construct());
        let frame = self.frames.index_mut(frame_index as usize);
        let value_index = frame.values.size() as i32;
        let opcode = iterator.next_opcode();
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
                let object_id = iterator.next_operand();
                self.object_positions.push_back_copy(*self.object_positions.index_mut(object_id as usize));
                let translated_value = TranslatedValue::new_duplicate_object(self.p(), object_id);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::ARGUMENTS_ELEMENTS => {
                let arguments_type = CreateArgumentsType::from_raw(iterator.next_operand() as u8);
                self.create_arguments_elements_translated_values(frame_index, fp, arguments_type, trace_file);
                return 0;
            }
            TranslationOpcode::ARGUMENTS_LENGTH => {
                (*frame).add(Ptr::to(&mut TranslatedValue::new_uint32(self.p(), self.actual_argument_count)));
                return 0;
            }
            TranslationOpcode::REST_LENGTH => {
                let rest_length: u32 = if self.actual_argument_count > self.formal_parameter_count {
                    self.actual_argument_count.wrapping_sub(self.formal_parameter_count)
                } else {
                    0
                };
                (*frame).add(Ptr::to(&mut TranslatedValue::new_uint32(self.p(), rest_length)));
                return 0;
            }
            TranslationOpcode::CAPTURED_OBJECT => {
                let field_count = iterator.next_operand();
                let object_index = self.object_positions.size() as i32;
                self.object_positions.push_back_move(ObjectPosition { frame_index, value_index });
                let translated_value = TranslatedValue::new_deferred_object(self.p(), field_count, object_index);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::STRING_CONCAT => {
                let object_index = self.object_positions.size() as i32;
                self.object_positions.push_back_move(ObjectPosition { frame_index, value_index });
                let translated_value = TranslatedValue::new_string_concat(self.p(), object_index);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_register(input_reg as u32);
                let uncompressed_value = Self::decompress_if_needed(value);
                let translated_value =
                    TranslatedValue::new_tagged(self.p(), TaggedObject::with_usize(uncompressed_value));
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::INT32_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_register(input_reg as u32);
                let translated_value = TranslatedValue::new_int32(self.p(), value as i32);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::INT32_REGISTER_WITH_OFFSET => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                let offset = iterator.next_operand();
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = add_with_wraparound(registers.get_register(input_reg as u32) as i32, offset);
                let translated_value = TranslatedValue::new_int32(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::INT64_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_register(input_reg as u32);
                let translated_value = TranslatedValue::new_int64(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::SIGNED_BIGINT64_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_register(input_reg as u32);
                let translated_value = TranslatedValue::new_int64_to_bigint(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::UNSIGNED_BIGINT64_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_register(input_reg as u32);
                let translated_value = TranslatedValue::new_uint64_to_bigint(self.p(), value as usize);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::UINT32_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_register(input_reg as u32);
                let translated_value = TranslatedValue::new_uint32(self.p(), value as u32);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::BOOL_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_register(input_reg as u32);
                let translated_value = TranslatedValue::new_bool(self.p(), value as u32);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::FLOAT_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_float_register(input_reg as u32);
                let translated_value = TranslatedValue::new_float(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::DOUBLE_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_double_register(input_reg as u32);
                let translated_value = TranslatedValue::new_double(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::HOLEY_DOUBLE_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_double_register(input_reg as u32);
                let translated_value = TranslatedValue::new_holey_double(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::SIMD128_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_simd128_register(input_reg as u32);
                let translated_value = TranslatedValue::new_simd128(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::TAGGED_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = *Ptr::new(fp.wrapping_add(slot_offset as usize) as *mut isize);
                let uncompressed_value = Self::decompress_if_needed(value);
                let translated_value =
                    TranslatedValue::new_tagged(self.p(), TaggedObject::with_usize(uncompressed_value));
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::INT32_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_uint32_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_int32(self.p(), value as i32);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::INT32_STACK_SLOT_WITH_OFFSET => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let offset = iterator.next_operand();
                let value = add_with_wraparound(Self::get_uint32_slot(fp, slot_offset) as i32, offset);
                let translated_value = TranslatedValue::new_int32(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::INT64_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_uint64_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_int64(self.p(), value as isize);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::SIGNED_BIGINT64_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_uint64_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_int64_to_bigint(self.p(), value as isize);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::UNSIGNED_BIGINT64_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_uint64_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_uint64_to_bigint(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::UINT32_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_uint32_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_uint32(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::BOOL_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_uint32_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_bool(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::FLOAT_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_float_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_float(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::DOUBLE_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_double_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_double(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::SIMD128_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_simd128_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_simd128(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::HOLEY_DOUBLE_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_double_slot(fp, slot_offset);
                let translated_value = TranslatedValue::new_holey_double(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::DOUBLE_LITERAL => {
                let low = iterator.next_operand_unsigned();
                let high = iterator.next_operand_unsigned();
                let value = Float64::from_bits(((high as usize) << 32) | low as usize);
                let translated_value = TranslatedValue::new_double(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::HOLEY_DOUBLE_LITERAL => {
                let low = iterator.next_operand_unsigned();
                let high = iterator.next_operand_unsigned();
                let value = Float64::from_bits(((high as usize) << 32) | low as usize);
                let translated_value = TranslatedValue::new_holey_double(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::LITERAL => {
                let literal_index = iterator.next_operand();
                let translated_value = literal_array.get(self.p(), literal_index);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::OPTIMIZED_OUT => {
                let translated_value = TranslatedValue::new_tagged(
                    self.p(),
                    TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(self.isolate).optimized_out().base.base.base,
                    ),
                );
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
        }
        fatal!(c"We should never get here - unexpected deopt info.")
    }

    pub unsafe fn create_next_translated_value_is_tracing(
        &self,
        frame_index: i32,
        iterator: Ptr<DeoptTranslationIterator>,
        literal_array: Ptr<DeoptimizationLiteralProvider>,
        fp: usize,
        registers: Ptr<RegisterValues>,
        trace_file: Ptr<IOFILE>,
    ) -> i32 {
        rt::local!(converter = NameConverter::construct());
        let frame = self.frames.index_mut(frame_index as usize);
        let value_index = frame.values.size() as i32;
        let opcode = iterator.next_opcode();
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
                let object_id = iterator.next_operand();
                printf_io_file(trace_file, c"duplicated object #%d".p(), rt::va!(object_id));
                self.object_positions.push_back_copy(*self.object_positions.index_mut(object_id as usize));
                let translated_value = TranslatedValue::new_duplicate_object(self.p(), object_id);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::ARGUMENTS_ELEMENTS => {
                let arguments_type = CreateArgumentsType::from_raw(iterator.next_operand() as u8);
                self.create_arguments_elements_translated_values(frame_index, fp, arguments_type, trace_file);
                return 0;
            }
            TranslationOpcode::ARGUMENTS_LENGTH => {
                printf_io_file(
                    trace_file,
                    c"arguments length field (length = %d)".p(),
                    rt::va!(self.actual_argument_count),
                );
                (*frame).add(Ptr::to(&mut TranslatedValue::new_uint32(self.p(), self.actual_argument_count)));
                return 0;
            }
            TranslationOpcode::REST_LENGTH => {
                let rest_length: u32 = if self.actual_argument_count > self.formal_parameter_count {
                    self.actual_argument_count.wrapping_sub(self.formal_parameter_count)
                } else {
                    0
                };
                printf_io_file(trace_file, c"rest length field (length = %d)".p(), rt::va!(rest_length));
                (*frame).add(Ptr::to(&mut TranslatedValue::new_uint32(self.p(), rest_length)));
                return 0;
            }
            TranslationOpcode::CAPTURED_OBJECT => {
                let field_count = iterator.next_operand();
                let object_index = self.object_positions.size() as i32;
                printf_io_file(
                    trace_file,
                    c"captured object #%d (length = %d)".p(),
                    rt::va!(object_index, field_count),
                );
                self.object_positions.push_back_move(ObjectPosition { frame_index, value_index });
                let translated_value = TranslatedValue::new_deferred_object(self.p(), field_count, object_index);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::STRING_CONCAT => {
                let object_index = self.object_positions.size() as i32;
                printf_io_file(trace_file, c"string concatenation #%d".p(), rt::va!(object_index));
                self.object_positions.push_back_move(ObjectPosition { frame_index, value_index });
                let translated_value = TranslatedValue::new_string_concat(self.p(), object_index);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_register(input_reg as u32);
                let uncompressed_value = Self::decompress_if_needed(value);
                printf_io_file(
                    trace_file,
                    c"0x%012lx ; %s ".p(),
                    rt::va!(uncompressed_value, converter.name_of_cpu_register(input_reg)),
                );
                short_print(TaggedObject::with_usize(uncompressed_value), trace_file);
                let translated_value =
                    TranslatedValue::new_tagged(self.p(), TaggedObject::with_usize(uncompressed_value));
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::INT32_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_register(input_reg as u32);
                printf_io_file(
                    trace_file,
                    c"%ld ; %s (int32)".p(),
                    rt::va!(value, converter.name_of_cpu_register(input_reg)),
                );
                let translated_value = TranslatedValue::new_int32(self.p(), value as i32);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::INT32_REGISTER_WITH_OFFSET => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                let offset = iterator.next_operand();
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = add_with_wraparound(registers.get_register(input_reg as u32) as i32, offset);
                printf_io_file(
                    trace_file,
                    c"%d ; %s (int32) %+d".p(),
                    rt::va!(value, converter.name_of_cpu_register(input_reg), offset),
                );
                let translated_value = TranslatedValue::new_int32(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::INT64_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_register(input_reg as u32);
                printf_io_file(
                    trace_file,
                    c"%ld ; %s (int64)".p(),
                    rt::va!(value, converter.name_of_cpu_register(input_reg)),
                );
                let translated_value = TranslatedValue::new_int64(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::SIGNED_BIGINT64_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_register(input_reg as u32);
                printf_io_file(
                    trace_file,
                    c"%ld ; %s (signed bigint64)".p(),
                    rt::va!(value, converter.name_of_cpu_register(input_reg)),
                );
                let translated_value = TranslatedValue::new_int64_to_bigint(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::UNSIGNED_BIGINT64_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_register(input_reg as u32);
                printf_io_file(
                    trace_file,
                    c"%ld ; %s (unsigned bigint64)".p(),
                    rt::va!(value, converter.name_of_cpu_register(input_reg)),
                );
                let translated_value = TranslatedValue::new_uint64_to_bigint(self.p(), value as usize);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::UINT32_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_register(input_reg as u32);
                printf_io_file(
                    trace_file,
                    c"%lu ; %s (uint32)".p(),
                    rt::va!(value, converter.name_of_cpu_register(input_reg)),
                );
                let translated_value = TranslatedValue::new_uint32(self.p(), value as u32);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::BOOL_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_register(input_reg as u32);
                printf_io_file(
                    trace_file,
                    c"%ld ; %s (bool)".p(),
                    rt::va!(value, converter.name_of_cpu_register(input_reg)),
                );
                let translated_value = TranslatedValue::new_bool(self.p(), value as u32);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::FLOAT_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_float_register(input_reg as u32);
                printf_io_file(
                    trace_file,
                    c"%e ; %s (float)".p(),
                    rt::va!(
                        value.get_scalar() as f64,
                        register_name_xmm_register(RegisterBase::from_code(input_reg as i8))
                    ),
                );
                let translated_value = TranslatedValue::new_float(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::DOUBLE_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_double_register(input_reg as u32);
                printf_io_file(
                    trace_file,
                    c"%e ; %s (double)".p(),
                    rt::va!(value.get_scalar(), register_name_xmm_register(RegisterBase::from_code(input_reg as i8))),
                );
                let translated_value = TranslatedValue::new_double(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::HOLEY_DOUBLE_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_double_register(input_reg as u32);
                if value.is_hole_nan() {
                    printf_io_file(trace_file, c"the hole".p(), rt::va!());
                } else {
                    printf_io_file(trace_file, c"%e".p(), rt::va!(value.get_scalar()));
                }
                printf_io_file(
                    trace_file,
                    c" ; %s (holey double)".p(),
                    rt::va!(register_name_xmm_register(RegisterBase::from_code(input_reg as i8))),
                );
                let translated_value = TranslatedValue::new_holey_double(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::SIMD128_REGISTER => {
                let input_reg = iterator.next_operand_unsigned() as i32;
                if registers.is_null() {
                    let translated_value = TranslatedValue::new_invalid(self.p());
                    (*frame).add(translated_value.p());
                    return translated_value.get_children_count();
                }
                let value = registers.get_simd128_register(input_reg as u32);
                let val = value.to_i8x16();
                printf_io_file(
                    trace_file,
                    c"%02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x ; %s (Simd128)"
                        .p(),
                    rt::va!(
                        *val.index_mut(0) as i32,
                        *val.index_mut(1) as i32,
                        *val.index_mut(2) as i32,
                        *val.index_mut(3) as i32,
                        *val.index_mut(4) as i32,
                        *val.index_mut(5) as i32,
                        *val.index_mut(6) as i32,
                        *val.index_mut(7) as i32,
                        *val.index_mut(8) as i32,
                        *val.index_mut(9) as i32,
                        *val.index_mut(10) as i32,
                        *val.index_mut(11) as i32,
                        *val.index_mut(12) as i32,
                        *val.index_mut(13) as i32,
                        *val.index_mut(14) as i32,
                        *val.index_mut(15) as i32,
                        register_name_xmm_register(RegisterBase::from_code(input_reg as i8))
                    ),
                );
                let translated_value = TranslatedValue::new_simd128(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::TAGGED_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = *Ptr::new(fp.wrapping_add(slot_offset as usize) as *mut isize);
                let uncompressed_value = Self::decompress_if_needed(value);
                printf_io_file(
                    trace_file,
                    c"0x%012lx ;  [fp %c %3d]  ".p(),
                    rt::va!(
                        uncompressed_value,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                short_print(TaggedObject::with_usize(uncompressed_value), trace_file);
                let translated_value =
                    TranslatedValue::new_tagged(self.p(), TaggedObject::with_usize(uncompressed_value));
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::INT32_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_uint32_slot(fp, slot_offset);
                printf_io_file(
                    trace_file,
                    c"%d ; (int32) [fp %c %3d] ".p(),
                    rt::va!(
                        value as i32,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::new_int32(self.p(), value as i32);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::INT32_STACK_SLOT_WITH_OFFSET => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let offset = iterator.next_operand();
                let value = add_with_wraparound(Self::get_uint32_slot(fp, slot_offset) as i32, offset);
                printf_io_file(
                    trace_file,
                    c"%d ; (int32) [fp %c %3d] %+d".p(),
                    rt::va!(
                        value,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs(),
                        offset
                    ),
                );
                let translated_value = TranslatedValue::new_int32(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::INT64_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_uint64_slot(fp, slot_offset);
                printf_io_file(
                    trace_file,
                    c"%ld ; (int64) [fp %c %3d] ".p(),
                    rt::va!(
                        value as isize,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::new_int64(self.p(), value as isize);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::SIGNED_BIGINT64_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_uint64_slot(fp, slot_offset);
                printf_io_file(
                    trace_file,
                    c"%ld ; (signed bigint64) [fp %c %3d] ".p(),
                    rt::va!(
                        value as isize,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::new_int64_to_bigint(self.p(), value as isize);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::UNSIGNED_BIGINT64_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_uint64_slot(fp, slot_offset);
                printf_io_file(
                    trace_file,
                    c"%ld ; (unsigned bigint64) [fp %c %3d] ".p(),
                    rt::va!(
                        value as isize,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::new_uint64_to_bigint(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::UINT32_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_uint32_slot(fp, slot_offset);
                printf_io_file(
                    trace_file,
                    c"%u ; (uint32) [fp %c %3d] ".p(),
                    rt::va!(
                        value,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::new_uint32(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::BOOL_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_uint32_slot(fp, slot_offset);
                printf_io_file(
                    trace_file,
                    c"%u ; (bool) [fp %c %3d] ".p(),
                    rt::va!(
                        value,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::new_bool(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::FLOAT_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_float_slot(fp, slot_offset);
                printf_io_file(
                    trace_file,
                    c"%e ; (float) [fp %c %3d] ".p(),
                    rt::va!(
                        value.get_scalar() as f64,
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::new_float(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::DOUBLE_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_double_slot(fp, slot_offset);
                printf_io_file(
                    trace_file,
                    c"%e ; (double) [fp %c %d] ".p(),
                    rt::va!(
                        value.get_scalar(),
                        if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32,
                        slot_offset.wrapping_abs()
                    ),
                );
                let translated_value = TranslatedValue::new_double(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::SIMD128_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_simd128_slot(fp, slot_offset);
                let val = value.to_i8x16();
                printf_io_file(trace_file, c"%02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x ; (Simd128) [fp %c %d]".p(), rt::va!(*val.index_mut(0) as i32, *val.index_mut(1) as i32, *val.index_mut(2) as i32, *val.index_mut(3) as i32, *val.index_mut(4) as i32, *val.index_mut(5) as i32, *val.index_mut(6) as i32, *val.index_mut(7) as i32, *val.index_mut(8) as i32, *val.index_mut(9) as i32, *val.index_mut(10) as i32, *val.index_mut(11) as i32, *val.index_mut(12) as i32, *val.index_mut(13) as i32, *val.index_mut(14) as i32, *val.index_mut(15) as i32, if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32, slot_offset.wrapping_abs()));
                let translated_value = TranslatedValue::new_simd128(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::HOLEY_DOUBLE_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(iterator.next_operand());
                let value = Self::get_double_slot(fp, slot_offset);
                if value.is_hole_nan() {
                    printf_io_file(trace_file, c"the hole".p(), rt::va!());
                } else {
                    printf_io_file(trace_file, c"%e".p(), rt::va!(value.get_scalar()));
                }
                printf_io_file(
                    trace_file,
                    c" ; (holey double) [fp %c %d] ".p(),
                    rt::va!(if slot_offset < 0 { b'-' as i8 } else { b'+' as i8 } as i32, slot_offset.wrapping_abs()),
                );
                let translated_value = TranslatedValue::new_holey_double(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::DOUBLE_LITERAL => {
                let low = iterator.next_operand_unsigned();
                let high = iterator.next_operand_unsigned();
                let value = Float64::from_bits(((high as usize) << 32) | low as usize);
                if value.is_nan() {
                    printf_io_file(
                        trace_file,
                        c"(double literal %e 0x%lx)".p(),
                        rt::va!(value.get_scalar(), value.get_bits()),
                    );
                } else {
                    printf_io_file(trace_file, c"(double literal %e)".p(), rt::va!(value.get_scalar()));
                }
                let translated_value = TranslatedValue::new_double(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::HOLEY_DOUBLE_LITERAL => {
                let low = iterator.next_operand_unsigned();
                let high = iterator.next_operand_unsigned();
                let value = Float64::from_bits(((high as usize) << 32) | low as usize);
                if value.is_hole_nan() {
                    printf_io_file(trace_file, c"(holey double literal hole nan)".p(), rt::va!());
                } else if value.is_undefined_nan() {
                    printf_io_file(trace_file, c"(holey double literal undefined nan)".p(), rt::va!());
                } else if value.is_nan() {
                    printf_io_file(
                        trace_file,
                        c"(holey double literal %e 0x%lx)".p(),
                        rt::va!(value.get_scalar(), value.get_bits()),
                    );
                } else {
                    printf_io_file(trace_file, c"(holey double literal %e)".p(), rt::va!(value.get_scalar()));
                }
                let translated_value = TranslatedValue::new_holey_double(self.p(), value);
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::LITERAL => {
                let literal_index = iterator.next_operand();
                let translated_value = literal_array.get(self.p(), literal_index);
                if matches!(translated_value.kind(), TranslatedValueKind::Tagged) {
                    printf_io_file(
                        trace_file,
                        c"0x%012lx ; (literal %2d) ".p(),
                        rt::va!(translated_value.raw_literal().ptr(), literal_index),
                    );
                    short_print(translated_value.raw_literal(), trace_file);
                } else {
                    match translated_value.kind() {
                        TranslatedValueKind::Double => {
                            if translated_value.double_value().is_nan() {
                                printf_io_file(
                                    trace_file,
                                    c"(wasm double literal %f 0x%lx)".p(),
                                    rt::va!(
                                        translated_value.double_value().get_scalar(),
                                        translated_value.double_value().get_bits()
                                    ),
                                );
                            } else {
                                printf_io_file(
                                    trace_file,
                                    c"(wasm double literal %f)".p(),
                                    rt::va!(translated_value.double_value().get_scalar()),
                                );
                            }
                        }
                        TranslatedValueKind::Float => {
                            if translated_value.float_value().is_nan() {
                                printf_io_file(
                                    trace_file,
                                    c"(wasm float literal %f 0x%x)".p(),
                                    rt::va!(
                                        translated_value.float_value().get_scalar() as f64,
                                        translated_value.float_value().get_bits()
                                    ),
                                );
                            } else {
                                printf_io_file(
                                    trace_file,
                                    c"(wasm float literal %f)".p(),
                                    rt::va!(translated_value.float_value().get_scalar() as f64),
                                );
                            }
                        }
                        TranslatedValueKind::Int64 => {
                            printf_io_file(
                                trace_file,
                                c"(wasm int64 literal %ld)".p(),
                                rt::va!(translated_value.int64_value()),
                            );
                        }
                        TranslatedValueKind::Int32 => {
                            printf_io_file(
                                trace_file,
                                c"(wasm int32 literal %d)".p(),
                                rt::va!(translated_value.int32_value()),
                            );
                        }
                        _ => {
                            printf_io_file(trace_file, c" (wasm literal) ".p(), rt::va!());
                        }
                    }
                }
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
            }
            TranslationOpcode::OPTIMIZED_OUT => {
                printf_io_file(trace_file, c"(optimized out)".p(), rt::va!());
                let translated_value = TranslatedValue::new_tagged(
                    self.p(),
                    TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(self.isolate).optimized_out().base.base.base,
                    ),
                );
                (*frame).add(translated_value.p());
                return translated_value.get_children_count();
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
        it: Ptr<DeoptTranslationIterator>,
        fp: usize,
        literals: Tagged<DeoptimizationLiteralArray>,
    ) -> optional_3<TaggedObject> {
        let opcode = it.next_opcode();
        match opcode {
            TranslationOpcode::LITERAL => {
                let literal_index = it.next_operand();
                optional_3::from_value(literals.get(literal_index))
            }
            TranslationOpcode::TAGGED_STACK_SLOT => {
                let slot_offset = OptimizedJSFrame::stack_slot_offset_relative_to_fp(it.next_operand());
                let value = *Ptr::new(fp.wrapping_add(slot_offset as usize) as *mut isize);
                optional_3::from_value(TaggedObject::with_usize(Self::decompress_if_needed(value)))
            }
            _ => {
                // Any other encoding (unboxed numerics, register-resident values,
                // captured objects, etc.) requires the full TranslatedState path to
                // materialize. Caller should fall back.
                it.skip_operands(translation_opcode_operand_count(opcode));
                optional_3::<TaggedObject>::from_nullopt_t(NULLOPT)
            }
        }
    }

    /// This constructor is for the purpose of merely inspecting an optimized
    /// frame. It is used by stack trace generation and various debugging features.
    pub unsafe fn construct_with_frame(&self, frame: Ptr<JavaScriptFrame>) {
        self.m().purpose = TranslatedStatePurpose::FrameInspection;
        self.frames.construct();
        self.m().isolate = Ptr::null();
        self.m().stack_frame_pointer = NULL_ADDRESS;
        self.m().object_positions = vector::<ObjectPosition, allocator<ObjectPosition>>::new();
        self.m().feedback_vector_handle = Handle_2::<FeedbackVector>::new();
        self.m().feedback_vector = <Tagged<FeedbackVector>>::new();
        self.m().feedback_slot = FeedbackSlot::new();
        let mut deopt_index = SafepointEntryBase::NO_DEOPT_INDEX;
        let code = frame.lookup_code();
        let data = frame.cast::<OptimizedJSFrame>().get_deoptimization_data(code, deopt_index.p());
        rt::dcheck!(!data.base.is_null() && deopt_index != SafepointEntryBase::NO_DEOPT_INDEX);
        rt::local!(
            it = DeoptimizationFrameTranslationIterator::construct(
                data.frame_translation(),
                data.translation_index(deopt_index).value()
            )
        );
        let actual_argc = frame.get_actual_argument_count();
        rt::object!(literals = DeoptimizationLiteralProvider::construct(data.literal_array()));
        // registers
        // trace file
        self.init(
            frame.isolate(),
            frame.fp(),
            frame.fp(),
            it.cast(),
            data.protected_literal_array(),
            literals,
            Ptr::null(),
            Ptr::null(),
            code.parameter_count_without_receiver() as u32,
            actual_argc,
        );
    }

    pub unsafe fn init(
        &self,
        isolate: Ptr<Isolate>,
        input_frame_pointer: usize,
        stack_frame_pointer: usize,
        iterator: Ptr<DeoptTranslationIterator>,
        protected_literal_array: Tagged<ProtectedFixedArray>,
        literal_array: Ptr<DeoptimizationLiteralProvider>,
        registers: Ptr<RegisterValues>,
        trace_file: Ptr<IOFILE>,
        formal_parameter_count: u32,
        actual_argument_count: u32,
    ) {
        // DCHECK(frames.empty());
        self.m().stack_frame_pointer = stack_frame_pointer;
        self.m().formal_parameter_count = formal_parameter_count;
        self.m().actual_argument_count = actual_argument_count;
        self.m().isolate = isolate;
        // Read out the 'header' translation.
        let opcode = iterator.next_opcode();
        check!(translation_opcode_is_begin(opcode), c"TranslationOpcodeIsBegin(opcode)");
        iterator.next_operand(); // Skip the lookback distance.
        let count = iterator.next_operand();
        self.frames.reserve_translated_frame(count as usize);
        iterator.next_operand(); // Drop JS frames count.
        if matches!(opcode, TranslationOpcode::BEGIN_WITH_FEEDBACK) {
            self.read_update_feedback(iterator, literal_array.get_on_heap_literals(), trace_file);
        }
        rt::scoped!(stack<i32, deque<i32>>, nested_counts = stack::<i32, deque<i32>>::new());
        // Read the frames
        for frame_index in 0..count {
            // Read the frame descriptor.
            {
                rt::object!(
                    TranslatedFrame,
                    t = self.create_next_translated_frame(
                        iterator,
                        protected_literal_array,
                        literal_array,
                        input_frame_pointer,
                        trace_file
                    )
                );
                self.frames.push_back_translated_frame(t);
            }
            let frame = self.frames.back_mut();
            // Read the values.
            let mut values_to_process = frame.get_value_count();
            while values_to_process > 0 || !nested_counts.empty() {
                if !trace_file.is_null() {
                    if nested_counts.empty() {
                        // For top level values, print the value number.
                        printf_io_file(
                            trace_file,
                            c"    %3i: ".p(),
                            rt::va!(frame.get_value_count().wrapping_sub(values_to_process)),
                        );
                    } else {
                        // Take care of indenting for nested values.
                        printf_io_file(trace_file, c"         ".p(), rt::va!());
                        let mut j: usize = 0;
                        while j < nested_counts.size() {
                            printf_io_file(trace_file, c"  ".p(), rt::va!());
                            j += 1;
                        }
                    }
                }
                let nested_count: i32 = if !trace_file.is_null() {
                    self.create_next_translated_value_is_tracing(
                        frame_index,
                        iterator,
                        literal_array,
                        input_frame_pointer,
                        registers,
                        trace_file,
                    )
                } else {
                    self.create_next_translated_value_no_is_tracing(
                        frame_index,
                        iterator,
                        literal_array,
                        input_frame_pointer,
                        registers,
                        trace_file,
                    )
                };
                if !trace_file.is_null() {
                    printf_io_file(trace_file, c"\n".p(), rt::va!());
                }
                // Update the value count and resolve the nesting.
                values_to_process = values_to_process.wrapping_sub(1);
                if nested_count > 0 {
                    nested_counts.push_copy::<128>(values_to_process.p());
                    values_to_process = nested_count;
                } else {
                    while values_to_process == 0 && !nested_counts.empty() {
                        values_to_process = *nested_counts.top_mut::<128>();
                        nested_counts.pop::<128>();
                    }
                }
            }
        }
        check!(
            !iterator.has_next_opcode() || translation_opcode_is_begin(iterator.next_opcode()),
            c"!iterator->HasNextOpcode() || TranslationOpcodeIsBegin(iterator->NextOpcode())"
        );
    }

    pub unsafe fn prepare(&self, stack_frame_pointer: usize) {
        for frame in rt::each(self.frames.begin_mut(), self.frames.end_mut()) {
            frame.handlify(self.isolate());
        }
        if !self.feedback_vector.base.is_null() {
            self.m().feedback_vector_handle =
                handle::<_, Handle_2<FeedbackVector>>(self.feedback_vector, self.isolate());
            self.m().feedback_vector = <Tagged<FeedbackVector>>::new();
        }
        self.m().stack_frame_pointer = stack_frame_pointer;
        self.update_from_previously_materialized_objects();
    }

    pub unsafe fn get_value_by_object_index(&self, object_index: i32) -> Ptr<TranslatedValue> {
        check_lt!(
            object_index as usize,
            self.object_positions.size(),
            c"static_cast<size_t>(object_index) < object_positions_.size()"
        );
        let pos = *self.object_positions.index_mut(object_index as usize);
        self.frames.index_mut(pos.frame_index as usize).values.index_mut(pos.value_index as usize)
    }

    pub unsafe fn resolve_string_concat(&self, slot: Ptr<TranslatedValue>) -> Handle_2<HeapObject> {
        if matches!(slot.materialization_state(), MaterializationState::Finished) {
            return slot.storage();
        }
        let _cmp = matches!(slot.materialization_state(), MaterializationState::Uninitialized);
        rt::check!(_cmp, v8_fatal, c"TranslatedValue::kUninitialized == slot->materialization_state()");
        let index = slot.object_index();
        let pos = *self.object_positions.index_mut(index as usize);
        let mut value_index = pos.value_index;
        let frame = self.frames.index_mut(pos.frame_index as usize);
        check_eq!(slot, frame.values.index_mut(value_index as usize), c"slot == &(frame->values_[value_index])");
        // TODO(dmercadier): try to avoid the recursive GetValue call.
        value_index = value_index.wrapping_add(1);
        let left_slot = frame.values.index_mut(value_index as usize);
        let left = left_slot.get_value();
        // Skipping the left input that we've just processed. Note that we can't just
        // do `value_index++`, because the left input could itself be a dematerialized
        // string concatenation, in which case it will occupy multiple slots.
        self.skip_slots(1, frame, value_index.p());
        let right_slot = frame.values.index_mut(value_index as usize);
        let right = right_slot.get_value();
        let result = self
            .isolate()
            .factory()
            .new_cons_string_left_handle(
                cast::<String, Object, _, _>(left),
                cast::<String, Object, _, _>(right),
                AllocationType::Young,
            )
            .to_handle_checked();
        slot.set_initialized_storage(Handle_2::from_handle(result));
        Handle_2::from_handle(result)
    }

    pub unsafe fn initialize_object_at(&self, mut slot: Ptr<TranslatedValue>) -> Handle_2<HeapObject> {
        let no_gc = DisallowGarbageCollection::new();
        slot = self.resolve_captured_object(slot);
        if !matches!(slot.materialization_state(), MaterializationState::Finished) {
            rt::scoped!(stack<i32, deque<i32>>, worklist = stack::<i32, deque<i32>>::new());
            worklist.push_move::<128>(Ptr::to(&mut slot.object_index()));
            slot.mark_finished();
            while !worklist.empty() {
                let index = *worklist.top_mut::<128>();
                worklist.pop::<128>();
                self.initialize_captured_object_at(index, worklist.p(), no_gc.p());
            }
        }
        slot.storage()
    }

    pub unsafe fn initialize_captured_object_at(
        &self,
        object_index: i32,
        worklist: Ptr<stack<i32, deque<i32>>>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) {
        check_lt!(
            object_index as usize,
            self.object_positions.size(),
            c"static_cast<size_t>(object_index) < object_positions_.size()"
        );
        let pos = *self.object_positions.index_mut(object_index as usize);
        let mut value_index = pos.value_index;
        let frame = self.frames.index_mut(pos.frame_index as usize);
        let slot = frame.values.index_mut(value_index as usize);
        value_index = value_index.wrapping_add(1);
        // Note that we cannot reach this point with kCapturedStringConcats slots,
        // since they have been already finalized in ensure_object_allocated_at and
        // ensure_captured_object_allocated_at.
        let _cmp = matches!(slot.materialization_state(), MaterializationState::Finished);
        rt::check!(_cmp, v8_fatal, c"TranslatedValue::kFinished == slot->materialization_state()");
        check!(slot.is_captured_object(), c"slot->IsCapturedObject()");
        // Ensure all fields are initialized.
        let mut children_init_index = value_index;
        let mut i: i32 = 0;
        while i < slot.get_children_count() {
            // If the field is an object that has not been initialized yet, queue it
            // for initialization (and mark it as such).
            let mut child_slot = frame.value_at(children_init_index);
            if child_slot.is_captured_object() || matches!(child_slot.kind(), TranslatedValueKind::DuplicatedObject) {
                child_slot = self.resolve_captured_object(child_slot);
                if !matches!(child_slot.materialization_state(), MaterializationState::Finished) {
                    let _cmp = matches!(child_slot.materialization_state(), MaterializationState::Allocated);
                    rt::check!(_cmp, v8_fatal, c"TranslatedValue::kAllocated == child_slot->materialization_state()");
                    worklist.push_move::<128>(Ptr::to(&mut child_slot.object_index()));
                    child_slot.mark_finished();
                }
            }
            self.skip_slots(1, frame, children_init_index.p());
            i += 1;
        }
        // Read the map.
        // The map should never be materialized, so let us check we already have
        // an existing object here.
        let _cmp = matches!(frame.values.index_mut(value_index as usize).kind(), TranslatedValueKind::Tagged);
        rt::check!(_cmp, v8_fatal, c"frame->values_[value_index].kind() == TranslatedValue::kTagged");
        let map = cast::<Map, Object, _, Handle_2<Map>>(frame.values.index_mut(value_index as usize).get_value());
        check!(is_map_heap_object(map.deref().base), c"IsMap(*map)");
        value_index = value_index.wrapping_add(1);
        // Handle the special cases.
        match map.instance_type() {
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
                self.initialize_first_header_field(frame, value_index.p(), slot, false, no_gc);
                self.initialize_object_with_tagged_fields_at(
                    frame,
                    value_index.p(),
                    slot,
                    DirectHandle::from_handle(map),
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
                self.initialize_first_header_field(frame, value_index.p(), slot, true, no_gc);
                self.initialize_object_with_tagged_fields_at(
                    frame,
                    value_index.p(),
                    slot,
                    DirectHandle::from_handle(map),
                    no_gc,
                    fixed_array_header_fields,
                );
            }
            _ => {
                check!(is_js_object_map(map.deref()), c"IsJSObjectMap(*map)");
                self.initialize_js_object_at(frame, value_index.p(), slot, DirectHandle::from_handle(map), no_gc);
            }
        }
        check_eq!(value_index, children_init_index, c"value_index == children_init_index");
    }

    pub unsafe fn ensure_object_allocated_at(&self, mut slot: Ptr<TranslatedValue>) {
        slot = self.resolve_captured_object(slot);
        if matches!(slot.kind(), TranslatedValueKind::CapturedStringConcat) {
            self.resolve_string_concat(slot);
            return;
        }
        if matches!(slot.materialization_state(), MaterializationState::Uninitialized) {
            rt::scoped!(stack<i32, deque<i32>>, worklist = stack::<i32, deque<i32>>::new());
            worklist.push_move::<128>(Ptr::to(&mut slot.object_index()));
            slot.mark_allocated();
            while !worklist.empty() {
                let index = *worklist.top_mut::<128>();
                worklist.pop::<128>();
                self.ensure_captured_object_allocated_at(index, worklist.p());
            }
        }
    }
}

impl TranslatedValue {
    /// Convenience wrapper around get_raw_value (checked).
    pub unsafe fn get_smi_value(&self) -> i32 {
        let value = self.get_raw_value();
        check!(is_smi_object(value), c"IsSmi(value)");
        cast::<Smi, Object, _, TaggedSmi>(value).value()
    }
}

impl TranslatedState {
    pub unsafe fn materialize_fixed_double_array(
        &self,
        frame: Ptr<TranslatedFrame>,
        value_index: Ptr<i32>,
        slot: Ptr<TranslatedValue>,
        map: DirectHandle<Map>,
    ) {
        check_ge!(slot.get_children_count(), 2, c"slot->GetChildrenCount() >= 2");
        let length = checked_cast_u32_i32(frame.values.index_mut(*value_index as usize).get_smi_value());
        let _cmp = cmp_eq_impl_i32_lhs(length, slot.get_children_count().wrapping_sub(2));
        rt::check!(_cmp, v8_fatal, c"length == slot->GetChildrenCount() - 2");
        *value_index.m() = (*value_index).wrapping_add(1);
        let array = cast::<FixedDoubleArray, FixedArrayBase, _, Handle_2<FixedDoubleArray>>(
            self.isolate().factory().new_fixed_double_array(length, AllocationType::Young),
        );
        check_gt_2!(length, 0, c"length > 0");
        for i in 0..length {
            check!(
                !frame.values.index_mut(*value_index as usize).is_captured_object(),
                c"!frame->values_[*value_index].IsCapturedObject()"
            );
            let value = frame.values.index_mut(*value_index as usize).get_double_value();
            array.set_raw(i, value);
            *value_index.m() = (*value_index).wrapping_add(1);
        }
        slot.set_storage(Handle_2::from_handle(array));
    }

    pub unsafe fn materialize_heap_number(
        &self,
        frame: Ptr<TranslatedFrame>,
        value_index: Ptr<i32>,
        slot: Ptr<TranslatedValue>,
    ) {
        check!(
            !frame.values.index_mut(*value_index as usize).is_captured_object(),
            c"!frame->values_[*value_index].IsCapturedObject()"
        );
        let mut value = frame.values.index_mut(*value_index as usize).get_double_value();
        if value.is_nan() {
            value = Float64::quiet_nan();
        }
        let box_ = self.isolate().factory().new_heap_number_young(value.get_scalar());
        *value_index.m() = (*value_index).wrapping_add(1);
        slot.set_storage(Handle_2::from_handle(box_));
    }

    pub unsafe fn materialize_uninitialized_heap_number(
        &self,
        frame: Ptr<TranslatedFrame>,
        value_index: Ptr<i32>,
        slot: Ptr<TranslatedValue>,
    ) {
        check!(
            !frame.values.index_mut(*value_index as usize).is_captured_object(),
            c"!frame->values_[*value_index].IsCapturedObject()"
        );
        DirectHandle::<Object, Handle<Object>>::from_handle(frame.values.index_mut(*value_index as usize).get_value());
        let box_ = Handle_2::<HeapObject>::from_handle(self.isolate().factory().new_uninitialized_heap_number());
        *value_index.m() = (*value_index).wrapping_add(1);
        slot.set_storage(box_);
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StorageKind {
    StoreTagged,
    StoreHeapObject,
}

impl TranslatedState {
    pub unsafe fn skip_slots(&self, mut slots_to_skip: i32, frame: Ptr<TranslatedFrame>, value_index: Ptr<i32>) {
        while slots_to_skip > 0 {
            let slot = frame.values.index_mut(*value_index as usize);
            *value_index.m() = (*value_index).wrapping_add(1);
            slots_to_skip -= 1;
            if slot.is_captured_object() || matches!(slot.kind(), TranslatedValueKind::CapturedStringConcat) {
                slots_to_skip = slots_to_skip.wrapping_add(slot.get_children_count());
            }
        }
    }

    pub unsafe fn ensure_captured_object_allocated_at(&self, object_index: i32, worklist: Ptr<stack<i32, deque<i32>>>) {
        check_lt!(
            object_index as usize,
            self.object_positions.size(),
            c"static_cast<size_t>(object_index) < object_positions_.size()"
        );
        let pos = *self.object_positions.index_mut(object_index as usize);
        let mut value_index = pos.value_index;
        let frame = self.frames.index_mut(pos.frame_index as usize);
        let slot = frame.values.index_mut(value_index as usize);
        value_index = value_index.wrapping_add(1);
        let _cmp = matches!(slot.materialization_state(), MaterializationState::Allocated);
        rt::check!(_cmp, v8_fatal, c"TranslatedValue::kAllocated == slot->materialization_state()");
        check!(slot.is_captured_object(), c"slot->IsCapturedObject()");
        // Read the map.
        // The map should never be materialized, so let us check we already have
        // an existing object here.
        let _cmp = matches!(frame.values.index_mut(value_index as usize).kind(), TranslatedValueKind::Tagged);
        rt::check!(_cmp, v8_fatal, c"frame->values_[value_index].kind() == TranslatedValue::kTagged");
        let map = cast::<Map, Object, _, Handle_2<Map>>(frame.values.index_mut(value_index as usize).get_value());
        check!(is_map_heap_object(map.deref().base), c"IsMap(*map)");
        value_index = value_index.wrapping_add(1);
        // Handle the special cases.
        match map.instance_type() {
            instance_types::FIXED_DOUBLE_ARRAY_TYPE => {
                // Materialize (i.e. allocate&initialize) the array and return since
                // there is no need to process the children.
                self.materialize_fixed_double_array(frame, value_index.p(), slot, DirectHandle::from_handle(map));
            }
            instance_types::HEAP_NUMBER_TYPE => {
                // Materialize (i.e. allocate&initialize) the heap number and return.
                // There is no need to process the children.
                self.materialize_heap_number(frame, value_index.p(), slot);
            }
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => {
                // Materialize (i.e. allocate&initialize) the uninitialized heap number
                // and return.
                // There is no need to process the children.
                self.materialize_uninitialized_heap_number(frame, value_index.p(), slot);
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
                let array_length = checked_cast_u32_i32(frame.values.index_mut(value_index as usize).get_smi_value());
                let instance_size = <TaggedArrayBase<FixedArray, Object>>::size_for(array_length as i32);
                check_eq!(
                    instance_size,
                    slot.get_children_count().wrapping_mul(TAGGED_SIZE),
                    c"instance_size == slot->GetChildrenCount() * kTaggedSize"
                );
                // Canonicalize empty fixed array.
                if map.deref().base.base.eq(ReadOnlyRoots::from_isolate(self.isolate())
                    .empty_fixed_array()
                    .base
                    .map()
                    .base
                    .base)
                    && array_length == 0
                {
                    slot.set_storage(Handle_2::from_handle(self.isolate().factory().empty_fixed_array()));
                } else {
                    // DCHECK_IMPLIES(slot->kind() == TranslatedValue::UniqueCapturedObject, *map !=
                    //     ReadOnlyRoots(isolate()).fixed_cow_array_map());
                    slot.set_storage(Handle_2::from_handle(self.allocate_storage_for(slot)));
                }
                // Make sure all the remaining children (after the map) are allocated.
                self.ensure_children_allocated(
                    slot.get_children_count().wrapping_sub(1),
                    frame,
                    value_index.p(),
                    worklist,
                );
            }
            instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE => {
                // Verify that the arguments size is correct.
                let args_length = checked_cast_u32_i32(frame.values.index_mut(value_index as usize).get_smi_value());
                let args_size =
                    <TaggedArrayBase<SloppyArgumentsElements, Union<Smi, Hole>>>::size_for(args_length as i32);
                check_eq!(
                    args_size,
                    slot.get_children_count().wrapping_mul(TAGGED_SIZE),
                    c"args_size == slot->GetChildrenCount() * kTaggedSize"
                );
                slot.set_storage(Handle_2::from_handle(self.allocate_storage_for(slot)));
                // Make sure all the remaining children (after the map) are allocated.
                self.ensure_children_allocated(
                    slot.get_children_count().wrapping_sub(1),
                    frame,
                    value_index.p(),
                    worklist,
                );
            }
            instance_types::PROPERTY_ARRAY_TYPE => {
                // Check we have the right size.
                let length_or_hash = frame.values.index_mut(value_index as usize).get_smi_value();
                let array_length = <BitField<i32, 0, 10>>::decode::<
                    { <BitField<i32, 0, 10>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_0 },
                >(length_or_hash as u32);
                let instance_size = PropertyArray::size_for(array_length);
                check_eq!(
                    instance_size,
                    slot.get_children_count().wrapping_mul(TAGGED_SIZE),
                    c"instance_size == slot->GetChildrenCount() * kTaggedSize"
                );
                slot.set_storage(Handle_2::from_handle(self.allocate_storage_for(slot)));
                // Make sure all the remaining children (after the map) are allocated.
                self.ensure_children_allocated(
                    slot.get_children_count().wrapping_sub(1),
                    frame,
                    value_index.p(),
                    worklist,
                );
            }
            _ => {
                self.ensure_js_object_allocated(slot, DirectHandle::from_handle(map));
                let mut remaining_children_count = slot.get_children_count().wrapping_sub(1);
                let properties_slot = frame.value_at(value_index);
                value_index = value_index.wrapping_add(1);
                remaining_children_count = remaining_children_count.wrapping_sub(1);
                if matches!(properties_slot.kind(), TranslatedValueKind::CapturedObject) {
                    // We are materializing the property array, so make sure we put the
                    // mutable heap numbers at the right places.
                    self.ensure_properties_allocated_and_marked(properties_slot, DirectHandle::from_handle(map));
                    self.ensure_children_allocated(
                        properties_slot.get_children_count(),
                        frame,
                        value_index.p(),
                        worklist,
                    );
                } else {
                    let _cmp = matches!(properties_slot.kind(), TranslatedValueKind::Tagged);
                    rt::check!(_cmp, v8_fatal, c"properties_slot->kind() == TranslatedValue::kTagged");
                }
                let elements_slot = frame.value_at(value_index);
                value_index = value_index.wrapping_add(1);
                remaining_children_count = remaining_children_count.wrapping_sub(1);
                if !is_js_array_map(map.deref()) {
                    // Handle this case with the other remaining children below.
                    value_index = value_index.wrapping_sub(1);
                    remaining_children_count = remaining_children_count.wrapping_add(1);
                } else if matches!(elements_slot.kind(), TranslatedValueKind::CapturedObject) {
                    // Mark JSArray elements backing stores as unique so they are not stored
                    // in MaterializedObjectStore, as left-trimming requires the owning
                    // JSArray to be the only on-heap reference to its elements store.
                    rt::dcheck!(matches!(elements_slot.materialization_state(), MaterializationState::Uninitialized));
                    elements_slot.mark_unique_captured_object();
                    // Handle this case with the other remaining children below.
                    value_index = value_index.wrapping_sub(1);
                    remaining_children_count = remaining_children_count.wrapping_add(1);
                } else {
                    let _cmp = matches!(elements_slot.kind(), TranslatedValueKind::Tagged);
                    rt::check!(_cmp, v8_fatal, c"elements_slot->kind() == TranslatedValue::kTagged");
                    elements_slot.get_value();
                    if matches!(self.purpose, TranslatedStatePurpose::FrameInspection) {
                        // We are materializing a JSArray for the purpose of frame inspection.
                        // If we were to construct it with the above elements value then an
                        // actual deopt later on might create another JSArray instance with
                        // the same elements store. That would violate the key assumption
                        // behind left-trimming.
                        elements_slot.replace_elements_array_with_copy();
                    }
                }
                // Make sure all the remaining children (after the map, properties store,
                // and possibly elements store) are allocated.
                self.ensure_children_allocated(remaining_children_count, frame, value_index.p(), worklist);
            }
        }
    }
}

impl TranslatedValue {
    pub unsafe fn replace_elements_array_with_copy(&self) {
        rt::dcheck!(matches!(self.kind(), TranslatedValueKind::Tagged));
        rt::dcheck!(matches!(self.materialization_state(), MaterializationState::Finished));
        let elements = cast::<FixedArrayBase, Object, _, Handle_2<FixedArrayBase>>(self.get_value());
        // DCHECK(is_fixed_array(*elements) || IsFixedDoubleArray(*elements));
        if is_fixed_double_array_heap_object(elements.deref().base) {
            // DCHECK(!elements->is_cow_array());
            self.set_storage(Handle_2::from_handle(self.isolate().factory().copy_fixed_double_array(cast::<
                FixedDoubleArray,
                FixedArrayBase,
                _,
                _,
            >(
                elements
            ))));
        } else if !elements.is_cow_array() {
            self.set_storage(Handle_2::from_handle(self.isolate().factory().copy_fixed_array(cast::<
                FixedArray,
                FixedArrayBase,
                _,
                _,
            >(elements))));
        }
    }
}

impl TranslatedState {
    pub unsafe fn ensure_children_allocated(
        &self,
        count: i32,
        frame: Ptr<TranslatedFrame>,
        value_index: Ptr<i32>,
        worklist: Ptr<stack<i32, deque<i32>>>,
    ) {
        // Ensure all children are allocated.
        for _ in 0..count {
            // If the field is an object that has not been allocated yet, queue it
            // for initialization (and mark it as such).
            let mut child_slot = frame.value_at(*value_index);
            if child_slot.is_captured_object() || matches!(child_slot.kind(), TranslatedValueKind::DuplicatedObject) {
                child_slot = self.resolve_captured_object(child_slot);
                if matches!(child_slot.kind(), TranslatedValueKind::CapturedStringConcat) {
                    self.resolve_string_concat(child_slot);
                } else if matches!(child_slot.materialization_state(), MaterializationState::Uninitialized) {
                    worklist.push_move::<128>(Ptr::to(&mut child_slot.object_index()));
                    child_slot.mark_allocated();
                }
            } else {
                // Make sure the simple values (heap numbers, etc.) are properly
                // initialized.
                child_slot.get_value();
            }
            self.skip_slots(1, frame, value_index);
        }
    }

    pub unsafe fn ensure_properties_allocated_and_marked(
        &self,
        properties_slot: Ptr<TranslatedValue>,
        map: DirectHandle<Map>,
    ) {
        let _cmp = matches!(properties_slot.materialization_state(), MaterializationState::Uninitialized);
        rt::check!(_cmp, v8_fatal, c"TranslatedValue::kUninitialized == properties_slot->materialization_state()");
        let object_storage = self.allocate_storage_for(properties_slot);
        properties_slot.mark_allocated();
        properties_slot.set_storage(Handle_2::from_handle(object_storage));
        let raw_map = map.deref();
        let raw_object_storage = object_storage.deref();
        // Set markers for out-of-object properties.
        let descriptors = map.instance_descriptors();
        let range = map.iterate_own_descriptors();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let index = FieldIndex::for_descriptor(raw_map, i);
            let representation = descriptors.get_details(i).representation();
            if !index.is_inobject() && (representation.is_double() || representation.is_heap_object()) {
                let outobject_index = index.outobject_array_index();
                let array_index = outobject_index.wrapping_mul(TAGGED_SIZE);
                raw_object_storage.set(array_index, StorageKind::StoreHeapObject as u8);
            }
            begin.inc();
        }
    }

    pub unsafe fn allocate_storage_for(&self, slot: Ptr<TranslatedValue>) -> Handle_2<ByteArray> {
        let allocate_size = ByteArray::length_for(slot.get_children_count().wrapping_mul(TAGGED_SIZE));
        // It is important to allocate all the objects tenured so that the marker
        // does not visit them.
        let object_storage = self.isolate().factory().new_byte_array(
            allocate_size,
            AllocationType::Old,
            AllocationAlignment::TaggedAligned,
        );
        let raw_object_storage = object_storage.deref();
        let object_storage_len = *Ptr::to(&mut object_storage.ulength()).value_move();
        for i in 0..object_storage_len {
            raw_object_storage.set(i as i32, StorageKind::StoreTagged as u8);
        }
        object_storage
    }

    pub unsafe fn ensure_js_object_allocated(&self, slot: Ptr<TranslatedValue>, map: DirectHandle<Map>) {
        check!(is_js_object_map(map.deref()), c"IsJSObjectMap(*map)");
        check_eq!(
            map.instance_size(),
            slot.get_children_count().wrapping_mul(TAGGED_SIZE),
            c"map->instance_size() == slot->GetChildrenCount() * kTaggedSize"
        );
        let object_storage = self.allocate_storage_for(slot);
        // Now we handle the interesting (JSObject) case.
        let raw_map = map.deref();
        let raw_object_storage = object_storage.deref();
        let descriptors = map.instance_descriptors();
        // Set markers for in-object properties.
        let range = raw_map.iterate_own_descriptors();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let index = FieldIndex::for_descriptor(raw_map, i);
            let representation = descriptors.get_details(i).representation();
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
                raw_object_storage.set(array_index, StorageKind::StoreHeapObject as u8);
            }
            begin.inc();
        }
        slot.set_storage(Handle_2::from_handle(object_storage));
    }

    pub unsafe fn get_resolved_slot(&self, frame: Ptr<TranslatedFrame>, value_index: i32) -> Ptr<TranslatedValue> {
        let mut slot = frame.value_at(value_index);
        if matches!(slot.kind(), TranslatedValueKind::DuplicatedObject) {
            slot = self.resolve_captured_object(slot);
        }
        let _cmp = !matches!(slot.materialization_state(), MaterializationState::Uninitialized);
        rt::check!(_cmp, v8_fatal, c"slot->materialization_state() != TranslatedValue::kUninitialized");
        slot
    }

    pub unsafe fn get_resolved_slot_and_advance(
        &self,
        frame: Ptr<TranslatedFrame>,
        value_index: Ptr<i32>,
    ) -> Ptr<TranslatedValue> {
        let slot = self.get_resolved_slot(frame, *value_index);
        self.skip_slots(1, frame, value_index);
        slot
    }

    pub unsafe fn get_value_and_advance(
        &self,
        frame: Ptr<TranslatedFrame>,
        value_index: Ptr<i32>,
    ) -> DirectHandle<Object, Handle<Object>> {
        let slot = self.get_resolved_slot(frame, *value_index);
        self.skip_slots(1, frame, value_index);
        DirectHandle::from_handle(slot.get_value())
    }

    pub unsafe fn prepare_object_for_layout_change(
        &self,
        object_storage: Handle_2<HeapObject>,
        children_count: i32,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) {
        // Notify the concurrent marker about the layout change.
        self.isolate().heap_mut().notify_object_layout_change(
            object_storage.deref_heap_object(),
            no_gc,
            InvalidateRecordedSlots::new(false),
            InvalidateExternalPointerSlots::new(false),
            0,
        );
        // Finish any sweeping so that it becomes safe to overwrite the ByteArray
        // headers. See chromium:1228036.
        self.isolate().heap_mut().ensure_sweeping_completed_for_object(object_storage.deref_heap_object());
    }

    pub unsafe fn initialize_js_object_at(
        &self,
        frame: Ptr<TranslatedFrame>,
        value_index: Ptr<i32>,
        mut slot: Ptr<TranslatedValue>,
        map: DirectHandle<Map>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) {
        let object_storage = cast::<HeapObject, HeapObject, _, Handle_2<HeapObject>>(slot.storage);
        rt::dcheck!(matches!(slot.kind(), TranslatedValueKind::CapturedObject));
        let children_count = slot.get_children_count();
        // The object should have at least a map and some payload.
        check_ge!(children_count, 2, c"children_count >= 2");
        self.prepare_object_for_layout_change(object_storage, children_count, no_gc);
        // Fill the property array field.
        let properties = self.get_value_and_advance(frame, value_index);
        <TaggedField<Object>>::store_i32(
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
        // DCHECK_EQ(TAGGED_SIZE, offsetof(JSObject, properties_or_hash));
        for i in 2..children_count {
            slot = self.get_resolved_slot_and_advance(frame, value_index);
            // Read out the marker and ensure the field is consistent with
            // what the markers in the storage say (note that all heap numbers
            // should be fully initialized by now).
            let offset = i.wrapping_mul(TAGGED_SIZE);
            let marker = object_storage.read_field::<u8>(offset as usize);
            let instance_type = map.instance_type();
            if is_js_function(instance_type) && offset as usize == offset_of!(JSFunction, dispatch_handle) {
                // The JSDispatchHandle will be materialized as a number, but we need
                // the raw value here. TODO(saelo): can we implement "proper" support
                // for JSDispatchHandles in the deoptimizer?
                let field_value = DirectHandle::<Object, Handle<Object>>::from_handle(slot.get_value());
                {
                    rt::check!(is_number(field_value.deref_object()), v8_fatal, c"IsNumber(*field_value)");
                }
                let handle = JSDispatchHandle::new(rt::f64_to_u32(Object::number_value(cast::<Number, Object, _, _>(
                    field_value.deref_object(),
                ))));
                object_storage.write_field(offset_of!(JSFunction, dispatch_handle), *handle.value_mut());
                continue;
            }
            if is_js_regexp(instance_type) && offset as usize == offset_of!(JSRegExp, data) {
                let field_value = <DirectHandle<HeapObject>>::from_handle(slot.storage());
                // If the value comes from the DeoptimizationLiteralArray, it is a
                // RegExpDataWrapper as we can't store TrustedSpace values in a FixedArray
                // directly.
                let value: Tagged<RegExpData> = if is::<
                    HeapObject,
                    _,
                    CastTraitsImpl<RegExpDataWrapper>,
                    CastTraitsRegExpDataWrapper,
                    (),
                    _,
                    CastTraitsRegExpDataWrapper,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(field_value.deref_heap_object())
                {
                    cast::<RegExpDataWrapper, HeapObject, _, Tagged<RegExpDataWrapper>>(field_value.deref_heap_object())
                        .data(IsolateForSandbox::from_isolate(self.isolate()))
                } else {
                    checked_cast::<
                        RegExpData,
                        HeapObject,
                        _,
                        Tagged<RegExpData>,
                        CastTraitsImpl<RegExpData>,
                        CastTraitsRegExpData,
                        (),
                        _,
                        CastTraitsRegExpData,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(field_value.deref_heap_object())
                };
                object_storage
                    .raw_trusted_pointer_field(offset, CppHeapPointerTagRange::new(REGEXP_DATA_TRUSTED_POINTER_TAG))
                    .release_store(Tagged::from_tagged(value));
                // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
                WriteBarrier::for_trusted_pointer(
                    object_storage.deref_heap_object(),
                    object_storage.deref_heap_object().raw_trusted_pointer_field(
                        offset,
                        CppHeapPointerTagRange::new(REGEXP_DATA_TRUSTED_POINTER_TAG),
                    ),
                    value.base,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                continue;
            }
            if marker as i32 == StorageKind::StoreHeapObject as i32 {
                let field_value = <DirectHandle<HeapObject>>::from_handle(slot.storage());
                <TaggedField<Object>>::store_i32(
                    object_storage.deref_heap_object(),
                    offset,
                    TaggedObject::from_tagged_impl(field_value.deref_heap_object().base),
                );
                // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
                WriteBarrier::for_value_heap_object(
                    object_storage.deref_heap_object(),
                    object_storage.deref_heap_object().raw_maybe_weak_field(offset),
                    field_value.deref_heap_object(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                continue;
            }
            let _cmp = StorageKind::StoreTagged as i32 == marker as i32;
            rt::check!(_cmp, v8_fatal, c"kStoreTagged == marker");
            let field_value = DirectHandle::<Object, Handle<Object>>::from_handle(slot.get_value());
            rt::dcheck!(
                !is_heap_number(field_value.deref_object())
                    || !is_smi_double(Object::number_value_object(field_value.deref_object()))
            );
            <TaggedField<Object>>::store_i32(object_storage.deref_heap_object(), offset, field_value.deref_object());
            write_barrier!(object_storage.deref_heap_object(), offset, field_value.deref_object());
        }
        object_storage.set_map_isolate(self.isolate(), map.deref(), RELEASE_STORE);
    }

    pub unsafe fn initialize_first_header_field(
        &self,
        frame: Ptr<TranslatedFrame>,
        value_index: Ptr<i32>,
        slot: Ptr<TranslatedValue>,
        is_fixed_array: bool,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) {
        let object_storage = cast::<HeapObject, HeapObject, _, Handle_2<HeapObject>>(slot.storage);
        let children_count = slot.get_children_count();
        // Skip the writes if we already have the canonical empty fixed array.
        if object_storage.deref_heap_object().base.eq(ReadOnlyRoots::from_isolate(self.isolate())
            .empty_fixed_array()
            .base
            .base
            .base)
        {
            check_eq!(2, children_count, c"2 == children_count");
            let length_value = self.get_value_and_advance(frame, value_index);
            let _cmp = cmp_eq_impl_lhs_object_smi(length_value.deref_object(), Smi::from_int(0));
            rt::check!(_cmp, v8_fatal, c"*length_value == Smi::FromInt(0)");
            return;
        }
        self.prepare_object_for_layout_change(object_storage, children_count, no_gc);
        let resolved_slot = self.get_resolved_slot_and_advance(frame, value_index);
        let offset = TAGGED_SIZE;
        if is_fixed_array {
            relaxed_store_i32(
                Ptr::new(
                    object_storage
                        .deref_heap_object()
                        .ptr()
                        .wrapping_add(offset as usize)
                        .wrapping_sub(HEAP_OBJECT_TAG as usize) as *mut i32,
                )
                .raw(),
                checked_cast_u32_i32(resolved_slot.get_smi_value()) as i32,
            );
        } else {
            let field_value = DirectHandle::<Object, Handle<Object>>::from_handle(resolved_slot.get_value());
            <TaggedField<Object>>::store_i32(object_storage.deref_heap_object(), offset, field_value.deref_object());
            write_barrier!(object_storage.deref_heap_object(), offset, field_value.deref_object());
        }
    }

    pub unsafe fn initialize_object_with_tagged_fields_at(
        &self,
        frame: Ptr<TranslatedFrame>,
        value_index: Ptr<i32>,
        mut slot: Ptr<TranslatedValue>,
        map: DirectHandle<Map>,
        no_gc: Ptr<DisallowGarbageCollection>,
        consumed_slots: i32,
    ) {
        let object_storage = cast::<HeapObject, HeapObject, _, Handle_2<HeapObject>>(slot.storage);
        let children_count = slot.get_children_count();
        if consumed_slots == children_count {
            return;
        }
        // Write the fields to the object.
        for i in consumed_slots..children_count {
            slot = self.get_resolved_slot_and_advance(frame, value_index);
            let offset = i.wrapping_mul(TAGGED_SIZE);
            let marker = object_storage.read_field::<u8>(offset as usize);
            let field_value: DirectHandle<Object, Handle<Object>> = if i > 1
                && marker as i32 == StorageKind::StoreHeapObject as i32
            {
                DirectHandle::<Object, Handle<Object>>::from_handle_heap_object(slot.storage())
            } else {
                check!(marker as i32 == StorageKind::StoreTagged as i32 || i == 1, c"marker == kStoreTagged || i == 1");
                // DCHECK_IMPLIES(IsHeapNumber(*field_value), !is_smi_double(Object::number_value(*field_value)));
                DirectHandle::<Object, Handle<Object>>::from_handle(slot.get_value())
            };
            <TaggedField<Object>>::store_i32(object_storage.deref_heap_object(), offset, field_value.deref_object());
            write_barrier!(object_storage.deref_heap_object(), offset, field_value.deref_object());
        }
        object_storage.set_map_isolate(self.isolate(), map.deref(), RELEASE_STORE);
    }

    pub unsafe fn resolve_captured_object(&self, mut slot: Ptr<TranslatedValue>) -> Ptr<TranslatedValue> {
        if matches!(slot.kind(), TranslatedValueKind::UniqueCapturedObject) {
            return slot;
        }
        while matches!(slot.kind(), TranslatedValueKind::DuplicatedObject) {
            slot = self.get_value_by_object_index(slot.object_index());
        }
        check!(matches!(slot.kind(), TranslatedValueKind::CapturedObject) || matches!(slot.kind(), TranslatedValueKind::CapturedStringConcat), c"slot->kind() == TranslatedValue::kCapturedObject || slot->kind() == TranslatedValue::kCapturedStringConcat");
        slot
    }

    pub unsafe fn get_frame_from_js_frame_index(&self, mut jsframe_index: i32) -> Ptr<TranslatedFrame> {
        for i in 0..self.frames.size() {
            if TranslatedFrame::is_java_script_frame(self.frames.index_mut(i).kind()) {
                if jsframe_index > 0 {
                    jsframe_index -= 1;
                } else {
                    return self.frames.index_mut(i);
                }
            }
        }
        Ptr::null()
    }

    pub unsafe fn get_arguments_info_from_js_frame_index(
        &self,
        mut jsframe_index: i32,
        args_count: Ptr<i32>,
    ) -> Ptr<TranslatedFrame> {
        let mut i: usize = 0;
        while i < self.frames.size() {
            if TranslatedFrame::is_java_script_frame(self.frames.index_mut(i).kind()) {
                if jsframe_index > 0 {
                    jsframe_index -= 1;
                } else {
                    let _cmp = matches!(self.frames.index_mut(i).kind(), TranslatedFrameKind::UnoptimizedFunction);
                    rt::check!(_cmp, v8_fatal, c"frames_[i].kind() == TranslatedFrame::kUnoptimizedFunction");
                    // We have the JS function frame, now check if it has arguments
                    // adaptor.
                    if i > 0
                        && matches!(self.frames.index_mut(i - 1).kind(), TranslatedFrameKind::InlinedExtraArguments)
                    {
                        *args_count.m() = self.frames.index_mut(i - 1).height() as i32;
                        return self.frames.index_mut(i - 1);
                    }
                    *args_count.m() = self.frames.index_mut(i).bytecode_array().parameter_count() as i32;
                    return self.frames.index_mut(i);
                }
            }
            i += 1;
        }
        Ptr::null()
    }

    /// Store newly materialized values into the isolate.
    pub unsafe fn store_materialized_values_and_deopt(&self, frame: Ptr<JavaScriptFrame>) {
        let materialized_store = self.isolate.materialized_object_store();
        let mut previously_materialized_objects = materialized_store.get(self.stack_frame_pointer);
        let marker = Handle::<Object>::from_handle(self.isolate.factory().arguments_marker());
        let length = checked_cast_u32_usize(self.object_positions.size());
        let mut new_store = false;
        if previously_materialized_objects.is_null() {
            previously_materialized_objects = <DirectHandle<FixedArray>>::from_handle(
                self.isolate.factory().new_fixed_array(length, AllocationType::Old, AllocationHint::new()),
            );
            for i in 0..length {
                previously_materialized_objects.set_value(i, marker.deref_object(), DEFAULT_MODE);
            }
            new_store = true;
        }
        check_eq!(
            length,
            *Ptr::to(&mut previously_materialized_objects.ulength()).value_move(),
            c"length == previously_materialized_objects->ulength().value()"
        );
        let mut value_changed = false;
        for i in 0..length {
            let pos = *self.object_positions.index_mut(i as usize);
            let value_info = self.frames.index_mut(pos.frame_index as usize).values.index_mut(pos.value_index as usize);
            check!(value_info.is_materialized_object(), c"value_info->IsMaterializedObject()");
            // Skip duplicate objects (i.e., those that point to some other object id).
            if value_info.object_index() as u32 != i {
                rt::dcheck!(!matches!(value_info.kind(), TranslatedValueKind::UniqueCapturedObject));
                continue;
            }
            let previous_value = DirectHandle::<Object, Handle<Object>>::with_object_object(
                previously_materialized_objects.get(i),
                self.isolate,
            );
            let mut value =
                DirectHandle::<Object, Handle<Object>>::with_object_object(value_info.get_raw_value(), self.isolate);
            // DCHECK_EQ(*previous_value, *marker);
            if !(value.is_identical_to(marker)
                || matches!(value_info.kind(), TranslatedValueKind::UniqueCapturedObject))
            {
                if previous_value.deref_object().eq(marker.deref_object().base) {
                    if is_smi_object(value.deref_object()) {
                        value = DirectHandle::<Object, Handle<Object>>::from_handle_heap_number(
                            self.isolate()
                                .factory()
                                .new_heap_number_young(Object::number_value_object(value.deref_object())),
                        );
                    }
                    previously_materialized_objects.set_value(i, value.deref_object(), DEFAULT_MODE);
                    value_changed = true;
                } else {
                    check!(previous_value.deref_object().eq(value.deref_object().base) || (is_heap_number(previous_value.deref_object()) && is_smi_object(value.deref_object()) && Object::number_value_object(previous_value.deref_object()) == Object::number_value_object(value.deref_object())), c"*previous_value == *value || (IsHeapNumber(*previous_value) && IsSmi(*value) && Object::NumberValue(*previous_value) == Object::NumberValue(*value))");
                }
            }
        }
        if new_store && value_changed {
            materialized_store.set(self.stack_frame_pointer, previously_materialized_objects);
            let _cmp = matches!(self.frames.index_mut(0).kind(), TranslatedFrameKind::UnoptimizedFunction);
            rt::check!(_cmp, v8_fatal, c"frames_[0].kind() == TranslatedFrame::kUnoptimizedFunction");
            let _cmp = cmp_eq_impl_lhs_js_function(frame.function(), self.frames.index_mut(0).front().get_raw_value());
            rt::check!(_cmp, v8_fatal, c"frame->function() == frames_[0].front().GetRawValue()");
            Deoptimizer::deoptimize_function(
                frame.function(),
                LazyDeoptimizeReason::FrameValueMaterialized,
                frame.lookup_code(),
            );
        }
    }

    pub unsafe fn update_from_previously_materialized_objects(&self) {
        let materialized_store = self.isolate.materialized_object_store();
        let previously_materialized_objects = materialized_store.get(self.stack_frame_pointer);
        // If we have no previously materialized objects, there is nothing to do.
        if previously_materialized_objects.is_null() {
            return;
        }
        let marker = DirectHandle::<Object, Handle<Object>>::from_handle_arguments_marker(
            self.isolate.factory().arguments_marker(),
        );
        let length = checked_cast_u32_usize(self.object_positions.size());
        check_eq!(
            length,
            *Ptr::to(&mut previously_materialized_objects.ulength()).value_move(),
            c"length == previously_materialized_objects->ulength().value()"
        );
        for i in 0..length {
            // For a previously materialized objects, inject their value into the
            // translated values.
            if previously_materialized_objects.get(i).ne(marker.deref_object().base) {
                let pos = *self.object_positions.index_mut(i as usize);
                let value_info =
                    self.frames.index_mut(pos.frame_index as usize).values.index_mut(pos.value_index as usize);
                check!(value_info.is_materialized_object(), c"value_info->IsMaterializedObject()");
                if matches!(value_info.kind(), TranslatedValueKind::CapturedObject)
                    || matches!(value_info.kind(), TranslatedValueKind::CapturedStringConcat)
                {
                    let object =
                        Handle::<Object>::with_object_object(previously_materialized_objects.get(i), self.isolate);
                    check!(is_heap_object(object.deref_object()), c"IsHeapObject(*object)");
                    value_info.set_initialized_storage(cast::<HeapObject, Object, _, _>(object));
                }
            }
        }
    }

    pub unsafe fn verify_materialized_objects(&self) {}

    pub unsafe fn do_update_feedback(&self, reason: DeoptimizeReason) -> bool {
        if !self.feedback_vector_handle.base.is_null() {
            check!(!self.feedback_slot.is_invalid(), c"!feedback_slot_.IsInvalid()");
            self.isolate().count_usage(UseCounterFeature::DeoptimizerDisableSpeculation);
            rt::local!(
                nexus = FeedbackNexus::construct(self.isolate(), self.feedback_vector_handle, self.feedback_slot)
            );
            match reason {
                DeoptimizeReason::OutOfBounds => {
                    nexus.next_speculation_mode(SpeculationMode::DisallowBoundsCheckSpeculation);
                }
                _ => {
                    nexus.set_speculation_mode(SpeculationMode::DisallowSpeculation);
                }
            }
            return true;
        }
        false
    }

    pub unsafe fn read_update_feedback(
        &self,
        iterator: Ptr<DeoptTranslationIterator>,
        literal_array: Tagged<DeoptimizationLiteralArray>,
        trace_file: Ptr<IOFILE>,
    ) {
        let _cmp = matches!(iterator.next_opcode(), TranslationOpcode::UPDATE_FEEDBACK);
        rt::check!(_cmp, v8_fatal, c"TranslationOpcode::UPDATE_FEEDBACK == iterator->NextOpcode()");
        self.m().feedback_vector =
            cast::<FeedbackVector, Object, _, Tagged<FeedbackVector>>(literal_array.get(iterator.next_operand()));
        self.m().feedback_slot = FeedbackSlot::with_id(iterator.next_operand());
        if !trace_file.is_null() {
            printf_io_file(
                trace_file,
                c"  reading FeedbackVector (slot %d)\n".p(),
                rt::va!(self.feedback_slot.to_int()),
            );
        }
    }
}
