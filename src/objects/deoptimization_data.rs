// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/deoptimization-data-inl.h, src/objects/deoptimization-data.cc, src/objects/deoptimization-data.h

use crate::include::v8_maybe;
use crate::lib::functional::function_2;
use crate::src::base::logging::{check, check_lt, unreachable, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::vector::Vector;
use crate::src::base::vlq::{vlq_decode, vlq_decode_unsigned_str};
use crate::src::codegen::source_position::InliningPosition;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationType, HeapObjectReferenceType, PtrComprCageBase};
use crate::src::common::ptr_compr::get_ptr_compr_cage_base;
use crate::src::deoptimizer::translation_opcode::{
    NUM_TRANSLATION_OPCODES, TranslationOpcode, is_translation_frame_opcode, is_translation_js_frame_opcode,
    translation_opcode_is_begin, translation_opcode_operand_count,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, unchecked_cast};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::casting::{CastTraitsImpl, cast, is, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::{DEFAULT_MODE, ProtectedFixedArray, TaggedArrayBase, TrustedWeakFixedArray};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_regexp::{RegExpData, RegExpDataWrapper};
use crate::src::objects::objects::{CastTraitsBytecodeArray, CastTraitsRegExpData, Object};
use crate::src::objects::pod_array::TrustedPodArray;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoWrapper};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion, Weak, make_weak_heap_object};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{MaybeObject, Union};
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::BytecodeOffset;
use rt::{Place as _, Ptr, Text as _};

// Has to be the last include (doesn't have include guards):

/// This class holds data required during deoptimization. It does not have its
/// own instance type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationLiteralArray {
    pub base: TrustedWeakFixedArray,
}

rt::derives!(DeoptimizationLiteralArray, base: TrustedWeakFixedArray);

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeoptimizationLiteralKind {
    Object,
    Number,
    SignedBigInt64,
    UnsignedBigInt64,
    Invalid,
    /// These kinds are used by Wasm only (as unoptimized JS doesn't have these
    /// types).
    WasmI31Ref,
    WasmInt32,
    WasmFloat32,
    WasmFloat64,
}

impl DeoptimizationLiteralKind {
    pub const WASM_INT64: Self = Self::SignedBigInt64;
}

impl DeoptimizationLiteralKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::WasmFloat64 as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// A deoptimization literal during code generation. For JS this is transformed
/// into a heap object after code generation. For Wasm the DeoptimizationLiteral
/// is directly used by the deoptimizer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationLiteral {
    pub kind: DeoptimizationLiteralKind,
    pub object: Handle<Object>,
}

impl DeoptimizationLiteral {
    #[inline(always)]
    pub unsafe fn number(&self) -> Ptr<f64> { Ptr::new(&raw const self.object as *mut f64) }

    #[inline(always)]
    pub unsafe fn float32(&self) -> Ptr<Float32> { Ptr::new(&raw const self.object as *mut Float32) }

    #[inline(always)]
    pub unsafe fn float64(&self) -> Ptr<Float64> { Ptr::new(&raw const self.object as *mut Float64) }

    #[inline(always)]
    pub unsafe fn int32(&self) -> Ptr<i32> { Ptr::new(&raw const self.object as *mut i32) }

    #[inline(always)]
    pub unsafe fn int64(&self) -> Ptr<isize> { Ptr::new(&raw const self.object as *mut isize) }

    #[inline(always)]
    pub unsafe fn uint64(&self) -> Ptr<usize> { Ptr::new(&raw const self.object as *mut usize) }
}

impl DeoptimizationLiteral {
    #[inline]
    pub unsafe fn new() -> Self { Self { kind: DeoptimizationLiteralKind::Invalid, object: Handle::new() } }

    #[inline]
    pub unsafe fn with_object(object: Handle<Object>) -> Self {
        let this = Self { kind: DeoptimizationLiteralKind::Object, object };
        check!(!this.object.is_null(), c"!object_.is_null()");
        this
    }

    #[inline]
    pub unsafe fn with_number(number: Float32) -> Self {
        let this = Self { kind: DeoptimizationLiteralKind::WasmFloat32, object: rt::room!(Handle<Object>) };
        *this.float32().m() = number;
        this
    }

    #[inline]
    pub unsafe fn with_number_float64(number: Float64) -> Self {
        let this = Self { kind: DeoptimizationLiteralKind::WasmFloat64, object: rt::room!(Handle<Object>) };
        *this.float64().m() = number;
        this
    }

    #[inline]
    pub unsafe fn with_number_f64(number: f64) -> Self {
        let this = Self { kind: DeoptimizationLiteralKind::Number, object: rt::room!(Handle<Object>) };
        *this.number().m() = number;
        this
    }

    #[inline]
    pub unsafe fn with_signed_bigint64(signed_bigint64: isize) -> Self {
        let this = Self { kind: DeoptimizationLiteralKind::SignedBigInt64, object: rt::room!(Handle<Object>) };
        *this.int64().m() = signed_bigint64;
        this
    }

    #[inline]
    pub unsafe fn with_unsigned_bigint64(unsigned_bigint64: usize) -> Self {
        let this = Self { kind: DeoptimizationLiteralKind::UnsignedBigInt64, object: rt::room!(Handle<Object>) };
        *this.uint64().m() = unsigned_bigint64;
        this
    }

    #[inline]
    pub unsafe fn with_int32(int32: i32) -> Self {
        let this = Self { kind: DeoptimizationLiteralKind::WasmInt32, object: rt::room!(Handle<Object>) };
        *this.int32().m() = int32;
        this
    }

    #[inline]
    pub unsafe fn with_smi(smi: TaggedSmi) -> Self {
        let this = Self { kind: DeoptimizationLiteralKind::WasmI31Ref, object: rt::room!(Handle<Object>) };
        *this.int32().m() = smi.value();
        this
    }

    #[inline]
    pub unsafe fn is_object(self, object: Handle<Object>) -> bool {
        matches!(self.kind, DeoptimizationLiteralKind::Object) && self.object.equals(object)
    }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        if self.kind != other.kind {
            return false;
        }
        match self.kind {
            DeoptimizationLiteralKind::Object => self.object.equals(other.object),
            DeoptimizationLiteralKind::Number => {
                bit_cast::<usize, f64>(self.number()) == bit_cast::<usize, f64>(other.number())
            }
            DeoptimizationLiteralKind::WasmI31Ref | DeoptimizationLiteralKind::WasmInt32 => {
                *self.int32() == *other.int32()
            }
            DeoptimizationLiteralKind::SignedBigInt64 => *self.int64() == *other.int64(),
            DeoptimizationLiteralKind::UnsignedBigInt64 => *self.uint64() == *other.uint64(),
            DeoptimizationLiteralKind::Invalid => true,
            DeoptimizationLiteralKind::WasmFloat32 => self.float32().get_bits() == other.float32().get_bits(),
            DeoptimizationLiteralKind::WasmFloat64 => self.float64().get_bits() == other.float64().get_bits(),
        }
    }

    #[inline]
    // DCHECK_EQ(kind, DeoptimizationLiteralKind::WasmFloat64);
    pub unsafe fn get_float64(self) -> Float64 { *self.float64() }

    #[inline]
    // DCHECK_EQ(kind, DeoptimizationLiteralKind::WasmFloat32);
    pub unsafe fn get_float32(self) -> Float32 { *self.float32() }

    #[inline]
    // DCHECK_EQ(kind, DeoptimizationLiteralKind::WASM_INT64);
    pub unsafe fn get_int64(self) -> isize { *self.int64() }

    #[inline]
    // DCHECK_EQ(kind, DeoptimizationLiteralKind::WasmInt32);
    pub unsafe fn get_int32(self) -> i32 { *self.int32() }

    #[inline]
    // DCHECK_EQ(kind, DeoptimizationLiteralKind::WasmI31Ref);
    pub unsafe fn get_smi(self) -> TaggedSmi { Smi::from_int(*self.int32()) }

    #[inline]
    pub unsafe fn validate(self) {
        let _cmp = !matches!(self.kind, DeoptimizationLiteralKind::Invalid);
        rt::check!(_cmp, v8_fatal, c"kind_ != DeoptimizationLiteralKind::kInvalid");
    }

    #[inline]
    pub unsafe fn kind(self) -> DeoptimizationLiteralKind {
        self.validate();
        self.kind
    }
}

rt::forward!(DeoptimizationLiteral as v8_maybe::New: new() -> Self = Self::new);
rt::forward!(DeoptimizationLiteral as NewWithNumber<Float32>: new(number: Float32) -> Self = Self::with_number);
rt::forward!(DeoptimizationLiteral as NewWithNumber<Float64>: new(number: Float64) -> Self = Self::with_number_float64);
rt::forward!(DeoptimizationLiteral as New<isize>: new(signed_bigint64: isize) -> Self = Self::with_signed_bigint64);
rt::forward!(DeoptimizationLiteral as New<usize>: new(unsigned_bigint64: usize) -> Self = Self::with_unsigned_bigint64);
rt::forward!(DeoptimizationLiteral as New<i32>: new(int32: i32) -> Self = Self::with_int32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationFrameTranslation {
    pub base: TrustedByteArray,
}

rt::derives!(DeoptimizationFrameTranslation, base: TrustedByteArray);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameCount {
    pub total_frame_count: i32,
    pub js_frame_count: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptTranslationIterator {
    pub buffer: Vector<u8>,
    pub index: i32,
    /// This decrementing counter indicates how many more times to read operations
    /// from the previous translation before continuing to move the index forward.
    pub remaining_ops_to_use_from_previous_translation: i32,
    /// An index into buffer for operations starting at a previous BEGIN, which
    /// can be used to read operations referred to by MATCH_PREVIOUS_TRANSLATION.
    pub previous_index: i32,
    /// When starting a new MATCH_PREVIOUS_TRANSLATION operation, we'll need to
    /// advance the previous_index by this many steps.
    pub ops_since_previous_index_was_updated: i32,
}

impl DeoptTranslationIterator {
    #[inline]
    pub unsafe fn skip_operands(&self, n: i32) {
        for _ in 0..n {
            self.next_operand();
        }
    }
}

/// Iterator over the deoptimization values. The iterator is not GC-safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationFrameTranslationIterator {
    pub base: DeoptTranslationIterator,
    pub no_gc: DisallowGarbageCollection,
}

rt::derives!(DeoptimizationFrameTranslationIterator, base: DeoptTranslationIterator);

/// DeoptimizationData is a fixed array used to hold the deoptimization data for
/// optimized code.  It also contains information about functions that were
/// inlined.  If N different functions were inlined then the first N elements of
/// the literal array will contain these functions.
///
/// It can be empty.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationData {
    pub base: ProtectedFixedArray,
}

rt::derives!(DeoptimizationData, base: ProtectedFixedArray);

impl DeoptimizationData {
    /// Layout description.  Indices in the array.
    pub const FRAME_TRANSLATION_INDEX: i32 = 0;

    pub const INLINED_FUNCTION_COUNT_INDEX: i32 = 1;

    pub const PROTECTED_LITERAL_ARRAY_INDEX: i32 = 2;

    pub const LITERAL_ARRAY_INDEX: i32 = 3;

    pub const OSR_BYTECODE_OFFSET_INDEX: i32 = 4;

    pub const OSR_PC_OFFSET_INDEX: i32 = 5;

    pub const OPTIMIZATION_ID_INDEX: i32 = 6;

    pub const WRAPPED_SHARED_FUNCTION_INFO_INDEX: i32 = 7;

    pub const INLINING_POSITIONS_INDEX: i32 = 8;

    pub const DEOPT_EXIT_START_INDEX: i32 = 9;

    pub const EAGER_DEOPT_COUNT_INDEX: i32 = 10;

    pub const LAZY_DEOPT_COUNT_INDEX: i32 = 11;

    pub const FIRST_DEOPT_ENTRY_INDEX: i32 = 12;

    /// Offsets of deopt entry elements relative to the start of the entry.
    pub const BYTECODE_OFFSET_RAW_OFFSET: i32 = 0;

    pub const TRANSLATION_INDEX_OFFSET: i32 = 1;

    pub const PC_OFFSET: i32 = 2;

    pub const DEOPT_ENTRY_SIZE: i32 = 3;

    pub const NOT_INLINED_INDEX: i32 = -1;

    #[inline]
    pub unsafe fn index_for_entry(i: i32) -> i32 {
        Self::FIRST_DEOPT_ENTRY_INDEX.wrapping_add(i.wrapping_mul(Self::DEOPT_ENTRY_SIZE))
    }

    #[inline]
    pub unsafe fn length_for(entry_count: i32) -> i32 { Self::index_for_entry(entry_count) }

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn frame_translation(&self) -> Tagged<DeoptimizationFrameTranslation> {
        trusted_cast::<DeoptimizationFrameTranslation, Union<Smi, TrustedObject>, _, _>(
            self.get(Self::FRAME_TRANSLATION_INDEX as u32),
        )
    }

    #[inline]
    pub unsafe fn set_frame_translation(&self, value: Tagged<DeoptimizationFrameTranslation>) {
        self.set_value(Self::FRAME_TRANSLATION_INDEX as u32, TaggedUnion::from_tagged(value), DEFAULT_MODE);
    }

    #[inline]
    pub unsafe fn inlined_function_count(&self) -> TaggedSmi {
        trusted_cast::<Smi, Union<Smi, TrustedObject>, _, _>(self.get(Self::INLINED_FUNCTION_COUNT_INDEX as u32))
    }

    #[inline]
    pub unsafe fn set_inlined_function_count(&self, value: TaggedSmi) {
        self.set(Self::INLINED_FUNCTION_COUNT_INDEX as u32, value);
    }

    #[inline]
    pub unsafe fn protected_literal_array(&self) -> Tagged<ProtectedFixedArray> {
        trusted_cast::<ProtectedFixedArray, Union<Smi, TrustedObject>, _, _>(
            self.get(Self::PROTECTED_LITERAL_ARRAY_INDEX as u32),
        )
    }

    #[inline]
    pub unsafe fn set_protected_literal_array(&self, value: Tagged<ProtectedFixedArray>) {
        self.set_value(Self::PROTECTED_LITERAL_ARRAY_INDEX as u32, TaggedUnion::from_tagged(value), DEFAULT_MODE);
    }

    #[inline]
    pub unsafe fn literal_array(&self) -> Tagged<DeoptimizationLiteralArray> {
        trusted_cast::<DeoptimizationLiteralArray, Union<Smi, TrustedObject>, _, _>(
            self.get(Self::LITERAL_ARRAY_INDEX as u32),
        )
    }

    #[inline]
    pub unsafe fn set_literal_array(&self, value: Tagged<DeoptimizationLiteralArray>) {
        self.set_value(Self::LITERAL_ARRAY_INDEX as u32, TaggedUnion::from_tagged(value), DEFAULT_MODE);
    }

    #[inline]
    pub unsafe fn set_osr_bytecode_offset(&self, value: TaggedSmi) {
        self.set(Self::OSR_BYTECODE_OFFSET_INDEX as u32, value);
    }

    #[inline]
    pub unsafe fn set_osr_pc_offset(&self, value: TaggedSmi) { self.set(Self::OSR_PC_OFFSET_INDEX as u32, value); }

    #[inline]
    pub unsafe fn optimization_id(&self) -> TaggedSmi {
        trusted_cast::<Smi, Union<Smi, TrustedObject>, _, _>(self.get(Self::OPTIMIZATION_ID_INDEX as u32))
    }

    #[inline]
    pub unsafe fn set_optimization_id(&self, value: TaggedSmi) { self.set(Self::OPTIMIZATION_ID_INDEX as u32, value); }

    #[inline]
    pub unsafe fn set_wrapped_shared_function_info(
        &self,
        value: TaggedUnion<Union<Smi, SharedFunctionInfoWrapper>, TaggedObject>,
    ) {
        self.set_value(
            Self::WRAPPED_SHARED_FUNCTION_INFO_INDEX as u32,
            TaggedUnion::from_tagged_union_3(value),
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn wrapped_shared_function_info(
        &self,
    ) -> TaggedUnion<Union<Smi, SharedFunctionInfoWrapper>, TaggedObject> {
        trusted_cast::<Union<Smi, SharedFunctionInfoWrapper>, Union<Smi, TrustedObject>, _, _>(
            self.get(Self::WRAPPED_SHARED_FUNCTION_INFO_INDEX as u32),
        )
    }

    #[inline]
    pub unsafe fn inlining_positions(&self) -> Tagged<TrustedPodArray<InliningPosition>> {
        trusted_cast::<TrustedPodArray<InliningPosition>, Union<Smi, TrustedObject>, _, _>(
            self.get(Self::INLINING_POSITIONS_INDEX as u32),
        )
    }

    #[inline]
    pub unsafe fn set_inlining_positions(&self, value: Tagged<TrustedPodArray<InliningPosition>>) {
        self.set_value(Self::INLINING_POSITIONS_INDEX as u32, TaggedUnion::from_tagged(value), DEFAULT_MODE);
    }

    #[inline]
    pub unsafe fn deopt_exit_start(&self) -> TaggedSmi {
        trusted_cast::<Smi, Union<Smi, TrustedObject>, _, _>(self.get(Self::DEOPT_EXIT_START_INDEX as u32))
    }

    #[inline]
    pub unsafe fn set_deopt_exit_start(&self, value: TaggedSmi) {
        self.set(Self::DEOPT_EXIT_START_INDEX as u32, value);
    }

    #[inline]
    pub unsafe fn eager_deopt_count(&self) -> TaggedSmi {
        trusted_cast::<Smi, Union<Smi, TrustedObject>, _, _>(self.get(Self::EAGER_DEOPT_COUNT_INDEX as u32))
    }

    #[inline]
    pub unsafe fn set_eager_deopt_count(&self, value: TaggedSmi) {
        self.set(Self::EAGER_DEOPT_COUNT_INDEX as u32, value);
    }

    #[inline]
    pub unsafe fn set_lazy_deopt_count(&self, value: TaggedSmi) {
        self.set(Self::LAZY_DEOPT_COUNT_INDEX as u32, value);
    }

    #[inline]
    pub unsafe fn bytecode_offset_raw(&self, i: i32) -> TaggedSmi {
        cast::<Smi, Union<Smi, TrustedObject>, _, _>(
            self.get((Self::index_for_entry(i) + Self::BYTECODE_OFFSET_RAW_OFFSET) as u32),
        )
    }

    #[inline]
    pub unsafe fn set_bytecode_offset_raw(&self, i: i32, value: TaggedSmi) {
        self.set((Self::index_for_entry(i) + Self::BYTECODE_OFFSET_RAW_OFFSET) as u32, value);
    }

    #[inline]
    pub unsafe fn set_translation_index(&self, i: i32, value: TaggedSmi) {
        self.set(Self::index_for_entry(i).wrapping_add(Self::TRANSLATION_INDEX_OFFSET) as u32, value);
    }

    #[inline]
    pub unsafe fn translation_index(&self, i: i32) -> TaggedSmi {
        cast::<Smi, Union<Smi, TrustedObject>, _, _>(
            self.get(Self::index_for_entry(i).wrapping_add(Self::TRANSLATION_INDEX_OFFSET) as u32),
        )
    }

    #[inline]
    pub unsafe fn pc(&self, i: i32) -> TaggedSmi {
        cast::<Smi, Union<Smi, TrustedObject>, _, _>(
            self.get(Self::index_for_entry(i).wrapping_add(Self::PC_OFFSET) as u32),
        )
    }

    #[inline]
    pub unsafe fn set_pc(&self, i: i32, value: TaggedSmi) {
        self.set(Self::index_for_entry(i).wrapping_add(Self::PC_OFFSET) as u32, value);
    }

    #[inline]
    pub unsafe fn get_shared_function_info(&self) -> Tagged<SharedFunctionInfo> {
        trusted_cast::<
            SharedFunctionInfoWrapper,
            Union<Smi, SharedFunctionInfoWrapper>,
            _,
            Tagged<SharedFunctionInfoWrapper>,
        >(self.wrapped_shared_function_info())
        .shared_info()
    }

    /// In case the innermost frame is a builtin continuation stub, then this field
    /// actually contains the builtin id. See uses of
    /// `Builtins::get_builtin_from_bytecode_offset`.
    /// TODO(olivf): Add some validation that callers do not misinterpret the
    /// result.
    #[inline]
    pub unsafe fn get_bytecode_offset_or_builtin_continuation_id(&self, i: i32) -> BytecodeOffset {
        BytecodeOffset::new(self.bytecode_offset_raw(i).value())
    }

    #[inline]
    pub unsafe fn set_bytecode_offset(&self, i: i32, value: BytecodeOffset) {
        self.set_bytecode_offset_raw(i, Smi::from_int(value.to_int()));
    }

    #[inline]
    pub unsafe fn deopt_count(&self) -> u32 {
        let len = *Ptr::to(&mut TrustedFixedArrayBase::ulength(self)).value_move();
        rt::dcheck!(len >= Self::FIRST_DEOPT_ENTRY_INDEX as u32);
        len.wrapping_sub(Self::FIRST_DEOPT_ENTRY_INDEX as u32) / Self::DEOPT_ENTRY_SIZE as u32
    }
}

impl DeoptimizationLiteralArray {
    /// Getters for literals. These include runtime checks that the pointer was not
    /// cleared, if the literal was held weakly.
    #[inline]
    pub unsafe fn get(&self, index: i32) -> TaggedObject {
        self.get_ptr_compr_cage_base(get_ptr_compr_cage_base(), index)
    }

    #[inline]
    pub unsafe fn get_ptr_compr_cage_base(&self, cage_base: PtrComprCageBase, index: i32) -> TaggedObject {
        let maybe =
            TaggedArrayBase::<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase>::get(self, index as u32);
        // Slots in the DeoptimizationLiteralArray should only be cleared when there
        // is no possible code path that could need that slot. This works because the
        // weakly-held deoptimization literals are basically local variables that
        // TurboFan has decided not to keep on the stack. Thus, if the deoptimization
        // literal goes away, then whatever code needed it should be unreachable. The
        // exception is currently running InstructionStream: in that case, the
        // deoptimization literals array might be the only thing keeping the target
        // object alive. Thus, when an InstructionStream is running, we strongly mark
        // all of its deoptimization literals.
        check!(!maybe.is_cleared_weak(), c"!maybe.IsCleared()");
        maybe.get_heap_object_or_smi()
    }

    /// TODO(jgruber): Swap these names around. It's confusing that this
    /// WeakFixedArray subclass redefines `get` with different semantics.
    #[inline]
    pub unsafe fn get_raw(
        &self,
        index: i32,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        TaggedArrayBase::<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase>::get(self, index as u32)
    }

    /// Setter for literals. This will set the object as strong or weak depending
    /// on InstructionStream::is_weak_object_in_optimized_code.
    #[inline]
    pub unsafe fn set(&self, index: i32, value: TaggedObject) {
        let maybe =
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_object(
                value,
            );
        if is::<
            Object,
            _,
            CastTraitsImpl<BytecodeArray>,
            CastTraitsBytecodeArray,
            (),
            _,
            CastTraitsBytecodeArray,
            (),
            _,
            _,
            _,
            _,
        >(value)
        {
            // The BytecodeArray lives in trusted space, so we cannot reference it from
            // a fixed array. However, we can use the BytecodeArray's wrapper object,
            // which exists for exactly this purpose.
            maybe.assign::<BytecodeWrapper, _>(
                trusted_cast::<BytecodeArray, Object, _, Tagged<BytecodeArray>>(value).wrapper(),
            );
        } else if is::<
            Object,
            _,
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
        >(value)
        {
            // Store the RegExpData wrapper if the sandbox is enabled, as data lives in
            // trusted space. We can't store a tagged value to a trusted space object
            // inside the sandbox, we'd need to go through the trusted pointer table.
            // Otherwise we can store the RegExpData object directly.
            maybe.assign::<RegExpDataWrapper, _>(
                trusted_cast::<RegExpData, Object, _, Tagged<RegExpData>>(value).wrapper(),
            );
        } else if Code::is_weak_object_in_deoptimization_literal_array(value) {
            maybe.assign::<Weak<HeapObject>, _>(make_weak_heap_object(cast::<HeapObject, MaybeObject, _, _>(maybe)));
        }
        TaggedArrayBase::<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase>::set_value(
            self,
            index as u32,
            maybe,
            DEFAULT_MODE,
        );
    }
}

impl DeoptimizationLiteral {
    pub unsafe fn reify_isolate(&self, isolate: Ptr<Isolate>) -> DirectHandle<Object, Handle<Object>> {
        self.validate();
        match self.kind {
            DeoptimizationLiteralKind::Object => return DirectHandle::from_handle(self.object),
            DeoptimizationLiteralKind::Number => {
                return DirectHandle::from_handle_number(isolate.factory().new_number_old(*self.number()));
            }
            DeoptimizationLiteralKind::SignedBigInt64 => {
                return DirectHandle::from_handle_bigint(BigInt::from_int64_isolate(
                    isolate,
                    *self.int64(),
                    AllocationType::Old,
                ));
            }
            DeoptimizationLiteralKind::UnsignedBigInt64 => {
                return DirectHandle::from_handle_bigint(BigInt::from_uint64_isolate(
                    isolate,
                    *self.uint64(),
                    AllocationType::Old,
                ));
            }
            DeoptimizationLiteralKind::WasmI31Ref
            | DeoptimizationLiteralKind::WasmInt32
            | DeoptimizationLiteralKind::WasmFloat32
            | DeoptimizationLiteralKind::WasmFloat64
            | DeoptimizationLiteralKind::Invalid => {}
        }
        unreachable!()
    }

    pub unsafe fn reify_local_isolate(&self, isolate: Ptr<LocalIsolate>) -> DirectHandle<Object, Handle<Object>> {
        self.validate();
        match self.kind {
            DeoptimizationLiteralKind::Object => return DirectHandle::from_handle(self.object),
            DeoptimizationLiteralKind::Number => {
                return DirectHandle::from_handle_number(isolate.factory().new_number_old(*self.number()));
            }
            DeoptimizationLiteralKind::SignedBigInt64 => {
                return DirectHandle::from_handle_bigint(BigInt::from_int64_local_isolate(
                    isolate,
                    *self.int64(),
                    AllocationType::Old,
                ));
            }
            DeoptimizationLiteralKind::UnsignedBigInt64 => {
                return DirectHandle::from_handle_bigint(BigInt::from_uint64_local_isolate(
                    isolate,
                    *self.uint64(),
                    AllocationType::Old,
                ));
            }
            DeoptimizationLiteralKind::WasmI31Ref
            | DeoptimizationLiteralKind::WasmInt32
            | DeoptimizationLiteralKind::WasmFloat32
            | DeoptimizationLiteralKind::WasmFloat64
            | DeoptimizationLiteralKind::Invalid => {}
        }
        unreachable!()
    }

    /// Serialization / deserialization support.
    /// `write` returns the number of bytes written into the vector.
    /// `read` writes into the out parameter and returns the number of bytes read.
    pub unsafe fn serialization_size(&self) -> usize {
        match self.kind {
            DeoptimizationLiteralKind::Invalid
            | DeoptimizationLiteralKind::Object
            | DeoptimizationLiteralKind::Number => {}
            DeoptimizationLiteralKind::SignedBigInt64 => return 1 + size_of::<isize>(),
            DeoptimizationLiteralKind::UnsignedBigInt64 => return 1 + size_of::<usize>(),
            DeoptimizationLiteralKind::WasmI31Ref | DeoptimizationLiteralKind::WasmInt32 => {
                return 1 + size_of::<i32>();
            }
            DeoptimizationLiteralKind::WasmFloat32 => return 1 + size_of::<Float32>(),
            DeoptimizationLiteralKind::WasmFloat64 => return 1 + size_of::<Float64>(),
        }
        unreachable!()
    }

    pub unsafe fn write(&self, buffer: Vector<u8>) -> usize {
        // DCHECK_LE(kSizeOfKind, buffer.size());
        *buffer.index(0).m() = self.kind() as u8;
        buffer.add_assign(SIZE_OF_KIND);
        let write_value = WriteClosure { buffer };
        match self.kind {
            DeoptimizationLiteralKind::Invalid
            | DeoptimizationLiteralKind::Object
            | DeoptimizationLiteralKind::Number => {}
            DeoptimizationLiteralKind::SignedBigInt64 => return write_value.call(*self.int64()),
            DeoptimizationLiteralKind::UnsignedBigInt64 => return write_value.call(*self.uint64()),
            DeoptimizationLiteralKind::WasmI31Ref | DeoptimizationLiteralKind::WasmInt32 => {
                return write_value.call(*self.int32());
            }
            DeoptimizationLiteralKind::WasmFloat32 => return write_value.call_2(*self.float32()),
            DeoptimizationLiteralKind::WasmFloat64 => return write_value.call_2(*self.float64()),
        }
        unreachable!()
    }
}

pub const SIZE_OF_KIND: usize = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteClosure {
    pub buffer: Vector<u8>,
}

impl WriteClosure {
    #[inline]
    pub unsafe fn call<value_auto: Copy>(&self, value: value_auto) -> usize {
        // DCHECK_LE(sizeof(value), buffer.size());
        self.buffer.data().cast::<value_auto>().write_unaligned(value);
        size_of::<value_auto>() + 1
    }

    #[inline]
    pub unsafe fn call_2<value_auto: Copy>(&self, mut value: value_auto) -> usize {
        // DCHECK_LE(sizeof(value), buffer.size());
        rt::memcpy_inline(
            self.buffer.data().cast::<rt::c_void>(),
            value.p().cast::<rt::c_void>(),
            size_of::<value_auto>(),
        );
        size_of::<value_auto>() + 1
    }
}

impl DeoptimizationLiteral {
    pub unsafe fn read(buffer: Vector<u8>, out: Ptr<Self>) -> usize {
        // DCHECK_NE(0, buffer.size());
        let kind = DeoptimizationLiteralKind::from_raw(*buffer.index(0));
        buffer.add_assign(READ_SIZE_OF_KIND);
        let read = ReadClosure { _empty: 0 }; // NOLINT(readability/braces)
        match kind {
            DeoptimizationLiteralKind::Invalid
            | DeoptimizationLiteralKind::Object
            | DeoptimizationLiteralKind::Number => {}
            DeoptimizationLiteralKind::SignedBigInt64 => {
                return read.call(buffer, out, Ptr::to(&mut rt::scoped(function_2::<isize, isize>::new()).0));
            }
            DeoptimizationLiteralKind::UnsignedBigInt64 => {
                return read.call(buffer, out, Ptr::to(&mut rt::scoped(function_2::<usize, usize>::new()).0));
            }
            DeoptimizationLiteralKind::WasmI31Ref => {
                return read.call_i32(
                    buffer,
                    out,
                    Ptr::to(
                        &mut rt::scoped::<function_2<i32, TaggedSmi>>(rt::function!(|value: i32| Smi::from_int(value)))
                            .0,
                    ),
                );
            }
            DeoptimizationLiteralKind::WasmInt32 => {
                return read.call(buffer, out, Ptr::to(&mut rt::scoped(function_2::<i32, i32>::new()).0));
            }
            DeoptimizationLiteralKind::WasmFloat32 => {
                return read.call_2(buffer, out, Ptr::to(&mut rt::scoped(function_2::<*mut Float32, Float32>::new()).0));
            }
            DeoptimizationLiteralKind::WasmFloat64 => {
                return read.call_2(buffer, out, Ptr::to(&mut rt::scoped(function_2::<*mut Float64, Float64>::new()).0));
            }
        }
        unreachable!()
    }
}

pub const READ_SIZE_OF_KIND: usize = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadClosure {
    pub _empty: u8,
}

impl ReadClosure {
    /// NOLINT(readability/braces)
    #[inline]
    pub unsafe fn call<T: Copy>(
        &self,
        buffer: Vector<u8>,
        out: Ptr<DeoptimizationLiteral>,
        convert: Ptr<function_2<T, T>>,
    ) -> usize
    where
        DeoptimizationLiteral: New<T>,
    {
        // DCHECK_LE(sizeof(value), buffer.size());
        let value: T = buffer.data().cast::<T>().read_unaligned();
        let result_value: T = if convert.to_bool() { convert.call_3(value) } else { value };
        *out.m() = <DeoptimizationLiteral as New<T>>::new(result_value);
        size_of::<T>() + 1
    }

    #[inline]
    pub unsafe fn call_2<T: Copy>(
        &self,
        buffer: Vector<u8>,
        out: Ptr<DeoptimizationLiteral>,
        convert: Ptr<function_2<*mut T, T>>,
    ) -> usize
    where
        T: v8_maybe::New,
        DeoptimizationLiteral: NewWithNumber<T>,
    {
        let mut value = <T as v8_maybe::New>::new();
        // DCHECK_LE(sizeof(value), buffer.size());
        rt::memcpy_inline(value.p().cast::<rt::c_void>(), buffer.data().cast::<rt::c_void>(), size_of::<T>());
        let result_value: T = if convert.to_bool() { convert.call(value) } else { value };
        *out.m() = <DeoptimizationLiteral as NewWithNumber<T>>::new(result_value);
        size_of::<T>() + 1
    }

    #[inline]
    pub unsafe fn call_i32(
        &self,
        buffer: Vector<u8>,
        out: Ptr<DeoptimizationLiteral>,
        convert: Ptr<function_2<i32, TaggedSmi>>,
    ) -> usize {
        // DCHECK_LE(sizeof(value), buffer.size());
        let value: i32 = buffer.data().cast::<i32>().read_unaligned();
        // DCHECK_NOT_NULL(convert);
        let result_value = convert.call_3(value);
        *out.m() = DeoptimizationLiteral::with_smi(result_value);
        size_of::<i32>() + 1
    }
}

pub trait NewWithNumber<T>: Sized {
    unsafe fn new(number: T) -> DeoptimizationLiteral;
}

pub trait New<T>: Sized {
    unsafe fn new(unsigned_bigint64: T) -> DeoptimizationLiteral;
}

impl DeoptimizationData {
    /// Allocates a DeoptimizationData.
    /// TODO(375937549): Convert deopt_entry_count to uint32_t.
    pub unsafe fn make(isolate: Ptr<Isolate>, deopt_entry_count: i32) -> Handle_2<Self> {
        unchecked_cast(isolate.factory().new_protected_fixed_array(Self::length_for(deopt_entry_count) as u32))
    }

    pub unsafe fn make_local_isolate(isolate: Ptr<LocalIsolate>, deopt_entry_count: i32) -> Handle_2<Self> {
        unchecked_cast(isolate.factory().new_protected_fixed_array(Self::length_for(deopt_entry_count) as u32))
    }

    pub unsafe fn empty(isolate: Ptr<Isolate>) -> Handle_2<Self> {
        unchecked_cast(isolate.factory().empty_protected_fixed_array())
    }

    pub unsafe fn empty_local_isolate(isolate: Ptr<LocalIsolate>) -> Handle_2<Self> {
        unchecked_cast(isolate.factory().empty_protected_fixed_array())
    }

    /// Returns the inlined function at the given position in literal_array, or the
    /// outer function if index == NOT_INLINED_INDEX.
    pub unsafe fn get_inlined_function(&self, index: i32) -> Tagged<SharedFunctionInfo> {
        if index == -1 {
            self.get_shared_function_info()
        } else {
            cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(self.literal_array().get(index))
        }
    }
}

impl DeoptTranslationIterator {
    pub unsafe fn construct(&self, buffer: Vector<u8>, index: i32) {
        self.m().buffer = buffer;
        self.m().index = index;
        self.m().remaining_ops_to_use_from_previous_translation = 0;
        self.m().previous_index = 0;
        self.m().ops_since_previous_index_was_updated = 0;
        // DCHECK(index >= 0 && index < buffer.length());
        // Starting at a location other than a BEGIN would make
        // MATCH_PREVIOUS_TRANSLATION instructions not work.
        // DCHECK(translation_opcode_is_begin(static_cast<TranslationOpcode>(buffer[index])));
    }
}

impl DeoptimizationFrameTranslationIterator {
    pub unsafe fn construct(&self, buffer: Tagged<DeoptimizationFrameTranslation>, index: i32) {
        DeoptTranslationIterator::construct(
            self,
            Vector::with_data(buffer.begin(), *Ptr::to(&mut buffer.ulength()).value_move() as usize).to_vector(),
            index,
        );
        _ = DisallowGarbageCollection::new();
    }
}

impl DeoptTranslationIterator {
    pub unsafe fn next_operand(&self) -> i32 {
        if self.remaining_ops_to_use_from_previous_translation != 0 {
            let value = vlq_decode(self.buffer.begin(), self.previous_index.p());
            rt::dcheck!(self.previous_index < self.index);
            value
        } else {
            let value = vlq_decode(self.buffer.begin(), self.index.p());
            // DCHECK_LE(index, buffer.length());
            value
        }
    }

    pub unsafe fn next_opcode_at_previous_index(&self) -> TranslationOpcode {
        let opcode = TranslationOpcode::from_raw(*self.buffer.index({
            let v = self.previous_index;
            self.m().previous_index = v.wrapping_add(1);
            v
        } as usize) as i32);
        rt::dcheck!((opcode as u32) < NUM_TRANSLATION_OPCODES as u32);
        rt::dcheck!(!matches!(opcode, TranslationOpcode::MATCH_PREVIOUS_TRANSLATION));
        rt::dcheck!(self.previous_index < self.index);
        opcode
    }

    pub unsafe fn next_unsigned_operand_at_previous_index(&self) -> u32 {
        let value = vlq_decode_unsigned_str(self.buffer.begin(), self.previous_index.p());
        rt::dcheck!(self.previous_index < self.index);
        value
    }

    pub unsafe fn next_operand_unsigned(&self) -> u32 {
        if self.remaining_ops_to_use_from_previous_translation != 0 {
            self.next_unsigned_operand_at_previous_index()
        } else {
            let value = vlq_decode_unsigned_str(self.buffer.begin(), self.index.p());
            // DCHECK_LE(index, buffer.length());
            value
        }
    }

    pub unsafe fn next_opcode(&self) -> TranslationOpcode {
        if self.remaining_ops_to_use_from_previous_translation != 0 {
            self.m().remaining_ops_to_use_from_previous_translation =
                self.remaining_ops_to_use_from_previous_translation.wrapping_sub(1);
        }
        if self.remaining_ops_to_use_from_previous_translation != 0 {
            return self.next_opcode_at_previous_index();
        }
        check_lt!(self.index, self.buffer.length(), c"index_ < buffer_.length()");
        let mut opcode_byte = *self.buffer.index({
            let v = self.index;
            self.m().index = v.wrapping_add(1);
            v
        } as usize);
        // If the opcode byte is greater than any valid opcode, then the opcode is
        // implicitly MATCH_PREVIOUS_TRANSLATION and the operand is the opcode byte
        // minus NUM_TRANSLATION_OPCODES. This special-case encoding of the most common
        // opcode saves some memory.
        if opcode_byte as i32 >= NUM_TRANSLATION_OPCODES {
            self.m().remaining_ops_to_use_from_previous_translation = opcode_byte as i32 - NUM_TRANSLATION_OPCODES;
            opcode_byte = TranslationOpcode::MATCH_PREVIOUS_TRANSLATION as u8;
        } else if opcode_byte == TranslationOpcode::MATCH_PREVIOUS_TRANSLATION as u8 {
            self.m().remaining_ops_to_use_from_previous_translation = self.next_operand_unsigned() as i32;
        }
        let mut opcode = TranslationOpcode::from_raw(opcode_byte as i32);
        // DCHECK_LE(index, buffer.length());
        rt::dcheck!((opcode as u32) < NUM_TRANSLATION_OPCODES as u32);
        if translation_opcode_is_begin(opcode) {
            let mut temp_index = self.index;
            // The first argument for BEGIN is the distance, in bytes, since the
            // previous BEGIN, or zero to indicate that MATCH_PREVIOUS_TRANSLATION will
            // not be used in this translation.
            let lookback_distance = vlq_decode_unsigned_str(self.buffer.begin(), temp_index.p());
            if lookback_distance != 0 {
                self.m().previous_index = self.index.wrapping_sub(1).wrapping_sub(lookback_distance as i32);
                // DCHECK(translation_opcode_is_begin(static_cast<TranslationOpcode>(buffer[previous_index])));
                // The previous BEGIN should specify zero as its lookback distance,
                // meaning it won't use MATCH_PREVIOUS_TRANSLATION.
                // DCHECK_EQ(buffer[previous_index + 1], 0);
            }
            self.m().ops_since_previous_index_was_updated = 1;
        } else if matches!(opcode, TranslationOpcode::MATCH_PREVIOUS_TRANSLATION) {
            let mut i: i32 = 0;
            while i < self.ops_since_previous_index_was_updated {
                self.skip_opcode_and_its_operands_at_previous_index();
                i += 1;
            }
            self.m().ops_since_previous_index_was_updated = 0;
            opcode = self.next_opcode_at_previous_index();
        } else {
            self.m().ops_since_previous_index_was_updated = self.ops_since_previous_index_was_updated.wrapping_add(1);
        }
        opcode
    }

    pub unsafe fn enter_begin_opcode(&self) -> FrameCount {
        self.next_opcode();
        // DCHECK(translation_opcode_is_begin(opcode));
        self.next_operand(); // Skip lookback distance.
        let frame_count = self.next_operand();
        let jsframe_count = self.next_operand();
        FrameCount { total_frame_count: frame_count, js_frame_count: jsframe_count }
    }

    pub unsafe fn seek_next_js_frame(&self) -> TranslationOpcode {
        while self.has_next_opcode() {
            let opcode = self.next_opcode();
            rt::dcheck!(!translation_opcode_is_begin(opcode));
            if is_translation_js_frame_opcode(opcode) {
                return opcode;
            } else {
                // Skip over operands to advance to the next opcode.
                self.skip_operands(translation_opcode_operand_count(opcode));
            }
        }
        unreachable!()
    }

    pub unsafe fn seek_next_frame(&self) -> TranslationOpcode {
        while self.has_next_opcode() {
            let opcode = self.next_opcode();
            rt::dcheck!(!translation_opcode_is_begin(opcode));
            if is_translation_frame_opcode(opcode) {
                return opcode;
            } else {
                // Skip over operands to advance to the next opcode.
                self.skip_operands(translation_opcode_operand_count(opcode));
            }
        }
        unreachable!()
    }

    pub unsafe fn has_next_opcode(&self) -> bool {
        self.index < self.buffer.length() || self.remaining_ops_to_use_from_previous_translation > 1
    }

    pub unsafe fn skip_opcode_and_its_operands_at_previous_index(&self) {
        let opcode = self.next_opcode_at_previous_index();
        let mut count = translation_opcode_operand_count(opcode);
        while count != 0 {
            self.next_unsigned_operand_at_previous_index();
            count = count.wrapping_sub(1);
        }
    }
}
