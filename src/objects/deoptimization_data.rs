// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/deoptimization-data-inl.h, src/objects/deoptimization-data.cc, src/objects/deoptimization-data.h

use crate::include::v8_maybe;
use crate::lib::functional::function_3;
use crate::lib::type_traits::CallWithSeed;
use crate::src::ast::modules;
use crate::src::ast::ast::NewNumber;
use crate::src::ast::ast_value_factory::Factory;
use crate::src::base::logging::{check, check_lt, unreachable, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::base::vlq::{vlq_decode, vlq_decode_unsigned_str};
use crate::src::codegen::source_position::InliningPosition;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationType, HeapObjectReferenceType, PtrComprCageBase};
use crate::src::common::ptr_compr::get_ptr_compr_cage_base;
use crate::src::copies::base::logging::cmp_ne_impl_deoptimization_literal_kind;
use crate::src::deoptimizer::translation_opcode::{
    NUM_TRANSLATION_OPCODES, TranslationOpcode, is_translation_frame_opcode, is_translation_js_frame_opcode,
    translation_opcode_is_begin, translation_opcode_operand_count,
};
use crate::src::execution::isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, unchecked_cast};
use crate::src::heap::factory;
use crate::src::heap::factory_base::{AllocateRawWithImmortalMap, FactoryBase, Isolate, ReadOnlyRoots};
use crate::src::heap::heap::Heap;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::bigint::{BigInt, FreshlyAllocatedBigInt, MutableBigInt, ThrowBigintTooBig};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::casting::{CastTraitsImpl, cast, is, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::{
    DEFAULT_MODE, ProtectedFixedArray, TaggedArrayBase, TaggedArrayBaseProtectedFixedArray, TrustedWeakFixedArray,
};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_regexp::{RegExpData, RegExpDataWrapper};
use crate::src::objects::objects::{CastTraitsBytecodeArray, CastTraitsRegExpData, Object};
use crate::src::objects::pod_array::TrustedPodArray;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoWrapper};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedHeapObjectWeak, TaggedObject, TaggedSmi, TaggedUnion, Weak, make_weak_heap_object,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{MaybeObject, Union};
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::BytecodeOffset;

// Has to be the last include (doesn't have include guards):

/// This class holds data required during deoptimization. It does not have its
/// own instance type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationLiteralArray {
    pub base: TrustedWeakFixedArray,
}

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
    pub unsafe fn number(&self) -> *mut f64 { &raw const self.object as *mut f64 }

    #[inline(always)]
    pub unsafe fn float32(&self) -> *mut Float32 { &raw const self.object as *mut Float32 }

    #[inline(always)]
    pub unsafe fn float64(&self) -> *mut Float64 { &raw const self.object as *mut Float64 }

    #[inline(always)]
    pub unsafe fn int32(&self) -> *mut i32 { &raw const self.object as *mut i32 }

    #[inline(always)]
    pub unsafe fn int64(&self) -> *mut isize { &raw const self.object as *mut isize }

    #[inline(always)]
    pub unsafe fn uint64(&self) -> *mut usize { &raw const self.object as *mut usize }
}

impl DeoptimizationLiteral {
    #[inline]
    pub unsafe fn new() -> Self { Self { kind: DeoptimizationLiteralKind::Invalid, object: Handle::<Object>::new() } }

    #[inline]
    pub unsafe fn with_object(object: Handle<Object>) -> Self {
        let this = Self { kind: DeoptimizationLiteralKind::Object, object };
        check!(!this.object.base.is_null(), c"!object_.is_null()");
        this
    }

    #[inline]
    pub unsafe fn with_number(number: Float32) -> Self {
        let mut this = Self { kind: DeoptimizationLiteralKind::WasmFloat32, object: rt::room!(Handle<Object>) };
        *this.float32() = number;
        this
    }

    #[inline]
    pub unsafe fn with_number_float64(number: Float64) -> Self {
        let mut this = Self { kind: DeoptimizationLiteralKind::WasmFloat64, object: rt::room!(Handle<Object>) };
        *this.float64() = number;
        this
    }

    #[inline]
    pub unsafe fn with_number_f64(number: f64) -> Self {
        let mut this = Self { kind: DeoptimizationLiteralKind::Number, object: rt::room!(Handle<Object>) };
        *this.number() = number;
        this
    }

    #[inline]
    pub unsafe fn with_signed_bigint64(signed_bigint64: isize) -> Self {
        let mut this = Self { kind: DeoptimizationLiteralKind::SignedBigInt64, object: rt::room!(Handle<Object>) };
        *this.int64() = signed_bigint64;
        this
    }

    #[inline]
    pub unsafe fn with_unsigned_bigint64(unsigned_bigint64: usize) -> Self {
        let mut this = Self { kind: DeoptimizationLiteralKind::UnsignedBigInt64, object: rt::room!(Handle<Object>) };
        *this.uint64() = unsigned_bigint64;
        this
    }

    #[inline]
    pub unsafe fn with_int32(int32: i32) -> Self {
        let mut this = Self { kind: DeoptimizationLiteralKind::WasmInt32, object: rt::room!(Handle<Object>) };
        *this.int32() = int32;
        this
    }

    #[inline]
    pub unsafe fn with_smi(smi: TaggedSmi) -> Self {
        let mut this = Self { kind: DeoptimizationLiteralKind::WasmI31Ref, object: rt::room!(Handle<Object>) };
        *this.int32() = smi.value();
        this
    }

    #[inline]
    pub unsafe fn is_object(self, object: Handle<Object>) -> bool {
        matches!(self.kind, DeoptimizationLiteralKind::Object) && self.object.equals(object)
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        if (*this).kind != (*other).kind {
            return false;
        }
        match (*this).kind {
            DeoptimizationLiteralKind::Object => (*this).object.equals((*other).object),
            DeoptimizationLiteralKind::Number => {
                bit_cast::<f64, usize>((*this).number()) == bit_cast::<f64, usize>((*other).number())
            }
            DeoptimizationLiteralKind::WasmI31Ref | DeoptimizationLiteralKind::WasmInt32 => {
                *(*this).int32() == *(*other).int32()
            }
            DeoptimizationLiteralKind::SignedBigInt64 => *(*this).int64() == *(*other).int64(),
            DeoptimizationLiteralKind::UnsignedBigInt64 => *(*this).uint64() == *(*other).uint64(),
            DeoptimizationLiteralKind::Invalid => true,
            DeoptimizationLiteralKind::WasmFloat32 => {
                (*(*this).float32()).get_bits() == (*(*other).float32()).get_bits()
            }
            DeoptimizationLiteralKind::WasmFloat64 => {
                (*(*this).float64()).get_bits() == (*(*other).float64()).get_bits()
            }
        }
    }

    #[inline]
    pub unsafe fn get_float64(mut self) -> Float64 { *self.float64() }

    #[inline]
    pub unsafe fn get_float32(mut self) -> Float32 { *self.float32() }

    #[inline]
    pub unsafe fn get_int64(mut self) -> isize { *self.int64() }

    #[inline]
    pub unsafe fn get_int32(mut self) -> i32 { *self.int32() }

    #[inline]
    pub unsafe fn get_smi(mut self) -> TaggedSmi { Smi::from_int(*self.int32()) }

    #[inline]
    pub unsafe fn validate(self) {
        let _cmp = cmp_ne_impl_deoptimization_literal_kind(self.kind, DeoptimizationLiteralKind::Invalid);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameCount {
    pub total_frame_count: i32,
    pub js_frame_count: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptTranslationIterator {
    pub buffer: ConstVector<u8>,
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
    pub unsafe fn skip_operands(this: *mut Self, n: i32) {
        for _ in 0..n {
            Self::next_operand(this);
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
    pub unsafe fn frame_translation(this: *const Self) -> Tagged<DeoptimizationFrameTranslation> {
        trusted_cast::<
            TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>,
            Tagged<DeoptimizationFrameTranslation>,
            DeoptimizationFrameTranslation,
            Union<Smi, TrustedObject>,
        >(TaggedArrayBaseProtectedFixedArray::get(
            &raw const (*this).base.base,
            Self::FRAME_TRANSLATION_INDEX as u32,
        ))
    }

    #[inline]
    pub unsafe fn set_frame_translation(this: *mut Self, value: Tagged<DeoptimizationFrameTranslation>) {
        TaggedArrayBaseProtectedFixedArray::set_value(
            &raw mut (*this).base.base,
            Self::FRAME_TRANSLATION_INDEX as u32,
            TaggedUnion::<Union<Smi, TrustedObject>, TaggedObject>::from_tagged::<DeoptimizationFrameTranslation>(
                value,
            ),
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn inlined_function_count(this: *const Self) -> TaggedSmi {
        trusted_cast::<TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>, TaggedSmi, Smi, Union<Smi, TrustedObject>>(
            TaggedArrayBaseProtectedFixedArray::get(
                &raw const (*this).base.base,
                Self::INLINED_FUNCTION_COUNT_INDEX as u32,
            ),
        )
    }

    #[inline]
    pub unsafe fn set_inlined_function_count(this: *mut Self, value: TaggedSmi) {
        TaggedArrayBaseProtectedFixedArray::set(
            &raw mut (*this).base.base,
            Self::INLINED_FUNCTION_COUNT_INDEX as u32,
            value,
        );
    }

    #[inline]
    pub unsafe fn protected_literal_array(this: *const Self) -> Tagged<ProtectedFixedArray> {
        trusted_cast::<
            TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>,
            Tagged<ProtectedFixedArray>,
            ProtectedFixedArray,
            Union<Smi, TrustedObject>,
        >(TaggedArrayBaseProtectedFixedArray::get(
            &raw const (*this).base.base,
            Self::PROTECTED_LITERAL_ARRAY_INDEX as u32,
        ))
    }

    #[inline]
    pub unsafe fn set_protected_literal_array(this: *mut Self, value: Tagged<ProtectedFixedArray>) {
        TaggedArrayBaseProtectedFixedArray::set_value(
            &raw mut (*this).base.base,
            Self::PROTECTED_LITERAL_ARRAY_INDEX as u32,
            TaggedUnion::<Union<Smi, TrustedObject>, TaggedObject>::from_tagged::<ProtectedFixedArray>(value),
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn literal_array(this: *const Self) -> Tagged<DeoptimizationLiteralArray> {
        trusted_cast::<
            TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>,
            Tagged<DeoptimizationLiteralArray>,
            DeoptimizationLiteralArray,
            Union<Smi, TrustedObject>,
        >(TaggedArrayBaseProtectedFixedArray::get(
            &raw const (*this).base.base,
            Self::LITERAL_ARRAY_INDEX as u32,
        ))
    }

    #[inline]
    pub unsafe fn set_literal_array(this: *mut Self, value: Tagged<DeoptimizationLiteralArray>) {
        TaggedArrayBaseProtectedFixedArray::set_value(
            &raw mut (*this).base.base,
            Self::LITERAL_ARRAY_INDEX as u32,
            TaggedUnion::<Union<Smi, TrustedObject>, TaggedObject>::from_tagged::<DeoptimizationLiteralArray>(value),
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn set_osr_bytecode_offset(this: *mut Self, value: TaggedSmi) {
        TaggedArrayBaseProtectedFixedArray::set(
            &raw mut (*this).base.base,
            Self::OSR_BYTECODE_OFFSET_INDEX as u32,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_osr_pc_offset(this: *mut Self, value: TaggedSmi) {
        TaggedArrayBaseProtectedFixedArray::set(&raw mut (*this).base.base, Self::OSR_PC_OFFSET_INDEX as u32, value);
    }

    #[inline]
    pub unsafe fn optimization_id(this: *const Self) -> TaggedSmi {
        trusted_cast::<TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>, TaggedSmi, Smi, Union<Smi, TrustedObject>>(
            TaggedArrayBaseProtectedFixedArray::get(&raw const (*this).base.base, Self::OPTIMIZATION_ID_INDEX as u32),
        )
    }

    #[inline]
    pub unsafe fn set_optimization_id(this: *mut Self, value: TaggedSmi) {
        TaggedArrayBaseProtectedFixedArray::set(&raw mut (*this).base.base, Self::OPTIMIZATION_ID_INDEX as u32, value);
    }

    #[inline]
    pub unsafe fn set_wrapped_shared_function_info(
        this: *mut Self,
        value: TaggedUnion<Union<Smi, SharedFunctionInfoWrapper>, TaggedObject>,
    ) {
        TaggedArrayBaseProtectedFixedArray::set_value(
            &raw mut (*this).base.base,
            Self::WRAPPED_SHARED_FUNCTION_INFO_INDEX as u32,
            TaggedUnion::<Union<Smi, TrustedObject>, TaggedObject>::from_tagged_union::<
                Union<Smi, SharedFunctionInfoWrapper>,
            >(value),
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn wrapped_shared_function_info(
        this: *const Self,
    ) -> TaggedUnion<Union<Smi, SharedFunctionInfoWrapper>, TaggedObject> {
        trusted_cast::<
            TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>,
            TaggedUnion<Union<Smi, SharedFunctionInfoWrapper>, TaggedObject>,
            Union<Smi, SharedFunctionInfoWrapper>,
            Union<Smi, TrustedObject>,
        >(TaggedArrayBaseProtectedFixedArray::get(
            &raw const (*this).base.base,
            Self::WRAPPED_SHARED_FUNCTION_INFO_INDEX as u32,
        ))
    }

    #[inline]
    pub unsafe fn inlining_positions(this: *const Self) -> Tagged<TrustedPodArray<InliningPosition>> {
        trusted_cast::<
            TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>,
            Tagged<TrustedPodArray<InliningPosition>>,
            TrustedPodArray<InliningPosition>,
            Union<Smi, TrustedObject>,
        >(TaggedArrayBaseProtectedFixedArray::get(
            &raw const (*this).base.base,
            Self::INLINING_POSITIONS_INDEX as u32,
        ))
    }

    #[inline]
    pub unsafe fn set_inlining_positions(this: *mut Self, value: Tagged<TrustedPodArray<InliningPosition>>) {
        TaggedArrayBaseProtectedFixedArray::set_value(
            &raw mut (*this).base.base,
            Self::INLINING_POSITIONS_INDEX as u32,
            TaggedUnion::<Union<Smi, TrustedObject>, TaggedObject>::from_tagged::<TrustedPodArray<InliningPosition>>(
                value,
            ),
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn deopt_exit_start(this: *const Self) -> TaggedSmi {
        trusted_cast::<TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>, TaggedSmi, Smi, Union<Smi, TrustedObject>>(
            TaggedArrayBaseProtectedFixedArray::get(&raw const (*this).base.base, Self::DEOPT_EXIT_START_INDEX as u32),
        )
    }

    #[inline]
    pub unsafe fn set_deopt_exit_start(this: *mut Self, value: TaggedSmi) {
        TaggedArrayBaseProtectedFixedArray::set(&raw mut (*this).base.base, Self::DEOPT_EXIT_START_INDEX as u32, value);
    }

    #[inline]
    pub unsafe fn eager_deopt_count(this: *const Self) -> TaggedSmi {
        trusted_cast::<TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>, TaggedSmi, Smi, Union<Smi, TrustedObject>>(
            TaggedArrayBaseProtectedFixedArray::get(&raw const (*this).base.base, Self::EAGER_DEOPT_COUNT_INDEX as u32),
        )
    }

    #[inline]
    pub unsafe fn set_eager_deopt_count(this: *mut Self, value: TaggedSmi) {
        TaggedArrayBaseProtectedFixedArray::set(
            &raw mut (*this).base.base,
            Self::EAGER_DEOPT_COUNT_INDEX as u32,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_lazy_deopt_count(this: *mut Self, value: TaggedSmi) {
        TaggedArrayBaseProtectedFixedArray::set(&raw mut (*this).base.base, Self::LAZY_DEOPT_COUNT_INDEX as u32, value);
    }

    #[inline]
    pub unsafe fn bytecode_offset_raw(this: *const Self, i: i32) -> TaggedSmi {
        cast::<TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>, TaggedSmi, Smi, Union<Smi, TrustedObject>>(
            TaggedArrayBaseProtectedFixedArray::get(
                &raw const (*this).base.base,
                (Self::index_for_entry(i) + Self::BYTECODE_OFFSET_RAW_OFFSET) as u32,
            ),
        )
    }

    #[inline]
    pub unsafe fn set_bytecode_offset_raw(this: *mut Self, i: i32, value: TaggedSmi) {
        TaggedArrayBaseProtectedFixedArray::set(
            &raw mut (*this).base.base,
            (Self::index_for_entry(i) + Self::BYTECODE_OFFSET_RAW_OFFSET) as u32,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_translation_index(this: *mut Self, i: i32, value: TaggedSmi) {
        TaggedArrayBaseProtectedFixedArray::set(
            &raw mut (*this).base.base,
            Self::index_for_entry(i).wrapping_add(Self::TRANSLATION_INDEX_OFFSET) as u32,
            value,
        );
    }

    #[inline]
    pub unsafe fn translation_index(this: *const Self, i: i32) -> TaggedSmi {
        cast::<TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>, TaggedSmi, Smi, Union<Smi, TrustedObject>>(
            TaggedArrayBaseProtectedFixedArray::get(
                &raw const (*this).base.base,
                Self::index_for_entry(i).wrapping_add(Self::TRANSLATION_INDEX_OFFSET) as u32,
            ),
        )
    }

    #[inline]
    pub unsafe fn pc(this: *const Self, i: i32) -> TaggedSmi {
        cast::<TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>, TaggedSmi, Smi, Union<Smi, TrustedObject>>(
            TaggedArrayBaseProtectedFixedArray::get(
                &raw const (*this).base.base,
                Self::index_for_entry(i).wrapping_add(Self::PC_OFFSET) as u32,
            ),
        )
    }

    #[inline]
    pub unsafe fn set_pc(this: *mut Self, i: i32, value: TaggedSmi) {
        TaggedArrayBaseProtectedFixedArray::set(
            &raw mut (*this).base.base,
            Self::index_for_entry(i).wrapping_add(Self::PC_OFFSET) as u32,
            value,
        );
    }

    #[inline]
    pub unsafe fn get_shared_function_info(this: *const Self) -> Tagged<SharedFunctionInfo> {
        SharedFunctionInfoWrapper::shared_info(
            trusted_cast::<
                TaggedUnion<Union<Smi, SharedFunctionInfoWrapper>, TaggedObject>,
                Tagged<SharedFunctionInfoWrapper>,
                SharedFunctionInfoWrapper,
                Union<Smi, SharedFunctionInfoWrapper>,
            >(Self::wrapped_shared_function_info(this))
            .arrow(),
        )
    }

    /// In case the innermost frame is a builtin continuation stub, then this field
    /// actually contains the builtin id. See uses of
    /// `Builtins::get_builtin_from_bytecode_offset`.
    /// TODO(olivf): Add some validation that callers do not misinterpret the
    /// result.
    #[inline]
    pub unsafe fn get_bytecode_offset_or_builtin_continuation_id(this: *const Self, i: i32) -> BytecodeOffset {
        BytecodeOffset::new(Self::bytecode_offset_raw(this, i).value())
    }

    #[inline]
    pub unsafe fn set_bytecode_offset(this: *mut Self, i: i32, value: BytecodeOffset) {
        Self::set_bytecode_offset_raw(this, i, Smi::from_int(value.to_int()));
    }

    #[inline]
    pub unsafe fn deopt_count(this: *const Self) -> u32 {
        let len =
            *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(&raw const (*this).base.base.base));
        len.wrapping_sub(Self::FIRST_DEOPT_ENTRY_INDEX as u32) / Self::DEOPT_ENTRY_SIZE as u32
    }
}

impl DeoptimizationLiteralArray {
    /// Getters for literals. These include runtime checks that the pointer was not
    /// cleared, if the literal was held weakly.
    #[inline]
    pub unsafe fn get(this: *const Self, index: i32) -> TaggedObject {
        Self::get_ptr_compr_cage_base(this, get_ptr_compr_cage_base(), index)
    }

    #[inline]
    pub unsafe fn get_ptr_compr_cage_base(this: *const Self, cage_base: PtrComprCageBase, index: i32) -> TaggedObject {
        let maybe = TaggedArrayBase::<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase>::get(
            this as *const TaggedArrayBase<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase>,
            index as u32,
        );
        // Slots in the DeoptimizationLiteralArray should only be cleared when there
        // is no possible code path that could need that slot. This works because the
        // weakly-held deoptimization literals are basically local variables that
        // TurboFan has decided not to keep on the stack. Thus, if the deoptimization
        // literal goes away, then whatever code needed it should be unreachable. The
        // exception is currently running InstructionStream: in that case, the
        // deoptimization literals array might be the only thing keeping the target
        // object alive. Thus, when an InstructionStream is running, we strongly mark
        // all of its deoptimization literals.
        check!(!maybe.base.is_cleared_weak(), c"!maybe.IsCleared()");
        maybe.base.get_heap_object_or_smi_weak()
    }

    /// TODO(jgruber): Swap these names around. It's confusing that this
    /// WeakFixedArray subclass redefines `get` with different semantics.
    #[inline]
    pub unsafe fn get_raw(
        this: *const Self,
        index: i32,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        TaggedArrayBase::<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase>::get(
            this as *const TaggedArrayBase<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase>,
            index as u32,
        )
    }

    /// Setter for literals. This will set the object as strong or weak depending
    /// on InstructionStream::is_weak_object_in_optimized_code.
    #[inline]
    pub unsafe fn set(this: *mut Self, index: i32, value: TaggedObject) {
        let mut maybe =
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_object(
                value,
            );
        if is::<
            TaggedObject,
            CastTraitsImpl<BytecodeArray>,
            Object,
            CastTraitsBytecodeArray,
            (),
            false,
            (),
            CastTraitsBytecodeArray,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
        {
            // The BytecodeArray lives in trusted space, so we cannot reference it from
            // a fixed array. However, we can use the BytecodeArray's wrapper object,
            // which exists for exactly this purpose.
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::assign::<
                Tagged<BytecodeWrapper>,
                BytecodeWrapper,
            >(
                &raw mut maybe,
                BytecodeArray::wrapper(
                    trusted_cast::<TaggedObject, Tagged<BytecodeArray>, BytecodeArray, Object>(value).arrow(),
                ),
            );
        } else if is::<
            TaggedObject,
            CastTraitsImpl<RegExpData>,
            Object,
            CastTraitsRegExpData,
            (),
            false,
            (),
            CastTraitsRegExpData,
            (),
            false,
            (),
            (),
            (),
            (),
        >(value)
        {
            // Store the RegExpData wrapper if the sandbox is enabled, as data lives in
            // trusted space. We can't store a tagged value to a trusted space object
            // inside the sandbox, we'd need to go through the trusted pointer table.
            // Otherwise we can store the RegExpData object directly.
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::assign::<
                Tagged<RegExpDataWrapper>,
                RegExpDataWrapper,
            >(
                &raw mut maybe,
                RegExpData::wrapper(
                    trusted_cast::<TaggedObject, Tagged<RegExpData>, RegExpData, Object>(value).arrow(),
                ),
            );
        } else if Code::is_weak_object_in_deoptimization_literal_array(value) {
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::assign::<
                TaggedHeapObjectWeak,
                Weak<HeapObject>,
            >(
                &raw mut maybe,
                make_weak_heap_object(cast::<
                    TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
                    TaggedHeapObject,
                    HeapObject,
                    MaybeObject,
                >(maybe)),
            );
        }
        TaggedArrayBase::<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase>::set_value(
            this as *mut TaggedArrayBase<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase>,
            index as u32,
            maybe,
            DEFAULT_MODE,
        );
    }
}

impl DeoptimizationLiteral {
    pub unsafe fn reify<IsolateT: Copy, T: Copy>(this: *const Self, isolate: *mut IsolateT) -> DirectHandle<Object>
    where
        FactoryBase<T>: NewNumber + AllocateRawWithImmortalMap + ReadOnlyRoots + Isolate<IsolateT>,
        IsolateT: Factory<T>,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt>,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
    {
        (*this).validate();
        match (*this).kind {
            DeoptimizationLiteralKind::Object => return DirectHandle::<Object>::from_handle((*this).object),
            DeoptimizationLiteralKind::Number => {
                return DirectHandle::<Object>::from_handle_number(<FactoryBase<T> as NewNumber>::new_number(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                    *(*this).number(),
                ));
            }
            DeoptimizationLiteralKind::SignedBigInt64 => {
                return DirectHandle::<Object>::from_handle_bigint(BigInt::from_int64::<IsolateT, T>(
                    isolate,
                    *(*this).int64(),
                    AllocationType::Old,
                ));
            }
            DeoptimizationLiteralKind::UnsignedBigInt64 => {
                return DirectHandle::<Object>::from_handle_bigint(BigInt::from_uint64::<IsolateT, T>(
                    isolate,
                    *(*this).uint64(),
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
    /// `Write` returns the number of bytes written into the vector.
    /// `Read` writes into the out parameter and returns the number of bytes read.
    pub unsafe fn serialization_size(this: *const Self) -> usize {
        match (*this).kind {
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

    pub unsafe fn write(this: *const Self, mut buffer: Vector<u8>) -> usize {
        *buffer.index(0) = (*this).kind() as u8;
        Vector::<u8>::add_assign(&raw mut buffer, SIZE_OF_KIND);
        let write_value = WriteClosure { buffer };
        match (*this).kind {
            DeoptimizationLiteralKind::Invalid
            | DeoptimizationLiteralKind::Object
            | DeoptimizationLiteralKind::Number => {}
            DeoptimizationLiteralKind::SignedBigInt64 => {
                return WriteClosure::call::<isize>(&raw const write_value, *(*this).int64());
            }
            DeoptimizationLiteralKind::UnsignedBigInt64 => {
                return WriteClosure::call::<usize>(&raw const write_value, *(*this).uint64());
            }
            DeoptimizationLiteralKind::WasmI31Ref | DeoptimizationLiteralKind::WasmInt32 => {
                return WriteClosure::call::<i32>(&raw const write_value, *(*this).int32());
            }
            DeoptimizationLiteralKind::WasmFloat32 => {
                return WriteClosure::call_2::<Float32>(&raw const write_value, *(*this).float32());
            }
            DeoptimizationLiteralKind::WasmFloat64 => {
                return WriteClosure::call_2::<Float64>(&raw const write_value, *(*this).float64());
            }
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
    pub unsafe fn call<value_auto: Copy>(this: *const Self, value: value_auto) -> usize {
        ((*this).buffer.data() as *mut value_auto).write_unaligned(value);
        size_of::<value_auto>() + 1
    }

    #[inline]
    pub unsafe fn call_2<value_auto: Copy>(this: *const Self, mut value: value_auto) -> usize {
        rt::memcpy_inline(
            (*this).buffer.data() as *mut rt::c_void,
            &raw mut value as *const rt::c_void,
            size_of::<value_auto>(),
        );
        size_of::<value_auto>() + 1
    }
}

impl DeoptimizationLiteral {
    pub unsafe fn read(mut buffer: ConstVector<u8>, out: *mut Self) -> usize {
        let kind = DeoptimizationLiteralKind::from_raw(*buffer.index(0));
        ConstVector::<u8>::add_assign(&raw mut buffer, READ_SIZE_OF_KIND);
        let read = DeoptimizationLiteralReadClosure_2 { _empty: 0 }; // NOLINT(readability/braces)
        match kind {
            DeoptimizationLiteralKind::Invalid
            | DeoptimizationLiteralKind::Object
            | DeoptimizationLiteralKind::Number => {}
            DeoptimizationLiteralKind::SignedBigInt64 => {
                return DeoptimizationLiteralReadClosure_2::call::<isize>(
                    &raw const read,
                    buffer,
                    out,
                    &mut rt::scoped(function_3::<isize, isize>::new()).0,
                );
            }
            DeoptimizationLiteralKind::UnsignedBigInt64 => {
                return DeoptimizationLiteralReadClosure_2::call::<usize>(
                    &raw const read,
                    buffer,
                    out,
                    &mut rt::scoped(function_3::<usize, usize>::new()).0,
                );
            }
            DeoptimizationLiteralKind::WasmI31Ref => {
                return {
                    rt::temp!(t, function_3<i32, TaggedSmi>);
                    DeoptimizationLiteralReadClosure_2::call_i32(&raw const read, buffer, out, {
                        function_3::<i32, TaggedSmi>::construct_2::<DeoptimizationLiteralReadClosure>(
                            t.p(),
                            DeoptimizationLiteralReadClosure { _empty: 0 },
                        );
                        t.live()
                    })
                };
            }
            DeoptimizationLiteralKind::WasmInt32 => {
                return DeoptimizationLiteralReadClosure_2::call::<i32>(
                    &raw const read,
                    buffer,
                    out,
                    &mut rt::scoped(function_3::<i32, i32>::new()).0,
                );
            }
            DeoptimizationLiteralKind::WasmFloat32 => {
                return DeoptimizationLiteralReadClosure_2::call_2::<Float32>(
                    &raw const read,
                    buffer,
                    out,
                    &mut rt::scoped(function_3::<*mut Float32, Float32>::new()).0,
                );
            }
            DeoptimizationLiteralKind::WasmFloat64 => {
                return DeoptimizationLiteralReadClosure_2::call_2::<Float64>(
                    &raw const read,
                    buffer,
                    out,
                    &mut rt::scoped(function_3::<*mut Float64, Float64>::new()).0,
                );
            }
        }
        unreachable!()
    }
}

pub const READ_SIZE_OF_KIND: usize = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationLiteralReadClosure_2 {
    pub _empty: u8,
}

impl DeoptimizationLiteralReadClosure_2 {
    /// NOLINT(readability/braces)
    #[inline]
    pub unsafe fn call<T: Copy>(
        this: *const Self,
        buffer: ConstVector<u8>,
        out: *mut DeoptimizationLiteral,
        convert: *mut function_3<T, T>,
    ) -> usize
    where
        DeoptimizationLiteral: New<T>,
    {
        let value: T = (buffer.data() as *const T).read_unaligned();
        let result_value: T =
            if function_3::<T, T>::to_bool(convert) { function_3::<T, T>::call(convert, value) } else { value };
        *out = <DeoptimizationLiteral as New<T>>::new(result_value);
        size_of::<T>() + 1
    }

    #[inline]
    pub unsafe fn call_2<T: Copy>(
        this: *const Self,
        buffer: ConstVector<u8>,
        out: *mut DeoptimizationLiteral,
        convert: *mut function_3<*mut T, T>,
    ) -> usize
    where
        T: v8_maybe::New,
        DeoptimizationLiteral: NewWithNumber<T>,
    {
        let mut value = <T as v8_maybe::New>::new();
        rt::memcpy_inline(&raw mut value as *mut rt::c_void, buffer.data() as *const rt::c_void, size_of::<T>());
        let result_value: T = if function_3::<*mut T, T>::to_bool(convert) {
            function_3::<*mut T, T>::call_2(convert, value)
        } else {
            value
        };
        *out = <DeoptimizationLiteral as NewWithNumber<T>>::new(result_value);
        size_of::<T>() + 1
    }

    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        buffer: ConstVector<u8>,
        out: *mut DeoptimizationLiteral,
        convert: *mut function_3<i32, TaggedSmi>,
    ) -> usize {
        let value: i32 = (buffer.data() as *const i32).read_unaligned();
        let result_value = function_3::<i32, TaggedSmi>::call(convert, value);
        *out = DeoptimizationLiteral::with_smi(result_value);
        size_of::<i32>() + 1
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationLiteralReadClosure {
    pub _empty: u8,
}

impl DeoptimizationLiteralReadClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, value: i32) -> TaggedSmi { Smi::from_int(value) }
}

pub trait NewWithNumber<T>: Sized {
    unsafe fn new(number: T) -> DeoptimizationLiteral;
}

pub trait New<T>: Sized {
    unsafe fn new(unsigned_bigint64: T) -> DeoptimizationLiteral;
}

rt::forward!(DeoptimizationLiteralReadClosure as CallWithSeed<i32, TaggedSmi, 0, 0>: call(this: *const Self, value: i32) -> TaggedSmi = Self::call);

impl DeoptimizationData {
    /// Allocates a DeoptimizationData.
    /// TODO(375937549): Convert deopt_entry_count to uint32_t.
    pub unsafe fn make(isolate: *mut isolate::Isolate, deopt_entry_count: i32) -> Handle<Self> {
        unchecked_cast::<ProtectedFixedArray, Self>(FactoryBase::<factory::Factory>::new_protected_fixed_array::<
            isolate::Isolate,
            Heap,
        >(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            Self::length_for(deopt_entry_count) as u32,
        ))
    }

    pub unsafe fn make_local_isolate(isolate: *mut LocalIsolate, deopt_entry_count: i32) -> Handle<Self> {
        unchecked_cast::<ProtectedFixedArray, Self>(FactoryBase::<LocalFactory>::new_protected_fixed_array::<
            LocalIsolate,
            LocalHeap,
        >(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            Self::length_for(deopt_entry_count) as u32,
        ))
    }

    pub unsafe fn empty(isolate: *mut isolate::Isolate) -> Handle<Self> {
        unchecked_cast::<ProtectedFixedArray, Self>(factory::Factory::empty_protected_fixed_array(
            isolate::Isolate::factory(isolate),
        ))
    }

    pub unsafe fn empty_local_isolate(isolate: *mut LocalIsolate) -> Handle<Self> {
        unchecked_cast::<ProtectedFixedArray, Self>(FactoryBase::<LocalFactory>::empty_protected_fixed_array::<
            LocalIsolate,
            LocalHeap,
        >(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
        ))
    }

    /// Returns the inlined function at the given position in literal_array, or the
    /// outer function if index == NOT_INLINED_INDEX.
    pub unsafe fn get_inlined_function(this: *mut Self, index: i32) -> Tagged<SharedFunctionInfo> {
        if index == -1 {
            Self::get_shared_function_info(this)
        } else {
            cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(
                DeoptimizationLiteralArray::get(Self::literal_array(this).arrow(), index),
            )
        }
    }
}

impl DeoptTranslationIterator {
    pub unsafe fn construct(this: *mut Self, buffer: ConstVector<u8>, index: i32) {
        (*this).buffer = buffer;
        (*this).index = index;
        (*this).remaining_ops_to_use_from_previous_translation = 0;
        (*this).previous_index = 0;
        (*this).ops_since_previous_index_was_updated = 0;
        // Starting at a location other than a BEGIN would make
        // MATCH_PREVIOUS_TRANSLATION instructions not work.
    }
}

impl DeoptimizationFrameTranslationIterator {
    pub unsafe fn construct(this: *mut Self, buffer: Tagged<DeoptimizationFrameTranslation>, index: i32) {
        DeoptTranslationIterator::construct(
            this as *mut DeoptTranslationIterator,
            Vector::<u8>::with_data(
                PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
                    buffer.arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>
                ),
                *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
                    buffer.arrow() as *const TrustedFixedArrayBase
                )) as usize,
            )
            .to_u8_vector(),
            index,
        );
        _ = DisallowGarbageCollection::new();
    }
}

impl DeoptTranslationIterator {
    pub unsafe fn next_operand(this: *mut Self) -> i32 {
        if (*this).remaining_ops_to_use_from_previous_translation != 0 {
            let value = vlq_decode((*this).buffer.begin(), &raw mut (*this).previous_index);
            value
        } else {
            let value = vlq_decode((*this).buffer.begin(), &raw mut (*this).index);
            value
        }
    }

    pub unsafe fn next_opcode_at_previous_index(this: *mut Self) -> TranslationOpcode {
        let opcode = TranslationOpcode::from_raw(*(*this).buffer.index({
            let v = (*this).previous_index;
            (*this).previous_index = v.wrapping_add(1);
            v
        } as usize) as i32);
        opcode
    }

    pub unsafe fn next_unsigned_operand_at_previous_index(this: *mut Self) -> u32 {
        let value = vlq_decode_unsigned_str((*this).buffer.begin(), &raw mut (*this).previous_index);
        value
    }

    pub unsafe fn next_operand_unsigned(this: *mut Self) -> u32 {
        if (*this).remaining_ops_to_use_from_previous_translation != 0 {
            Self::next_unsigned_operand_at_previous_index(this)
        } else {
            let value = vlq_decode_unsigned_str((*this).buffer.begin(), &raw mut (*this).index);
            value
        }
    }

    pub unsafe fn next_opcode(this: *mut Self) -> TranslationOpcode {
        if (*this).remaining_ops_to_use_from_previous_translation != 0 {
            (*this).remaining_ops_to_use_from_previous_translation =
                (*this).remaining_ops_to_use_from_previous_translation.wrapping_sub(1);
        }
        if (*this).remaining_ops_to_use_from_previous_translation != 0 {
            return Self::next_opcode_at_previous_index(this);
        }
        check_lt!((*this).index, (*this).buffer.length(), c"index_ < buffer_.length()");
        let mut opcode_byte = *(*this).buffer.index({
            let v = (*this).index;
            (*this).index = v.wrapping_add(1);
            v
        } as usize);
        // If the opcode byte is greater than any valid opcode, then the opcode is
        // implicitly MATCH_PREVIOUS_TRANSLATION and the operand is the opcode byte
        // minus NUM_TRANSLATION_OPCODES. This special-case encoding of the most common
        // opcode saves some memory.
        if opcode_byte as i32 >= NUM_TRANSLATION_OPCODES {
            (*this).remaining_ops_to_use_from_previous_translation = opcode_byte as i32 - NUM_TRANSLATION_OPCODES;
            opcode_byte = TranslationOpcode::MATCH_PREVIOUS_TRANSLATION as u8;
        } else if opcode_byte == TranslationOpcode::MATCH_PREVIOUS_TRANSLATION as u8 {
            (*this).remaining_ops_to_use_from_previous_translation = Self::next_operand_unsigned(this) as i32;
        }
        let mut opcode = TranslationOpcode::from_raw(opcode_byte as i32);
        if translation_opcode_is_begin(opcode) {
            let mut temp_index = (*this).index;
            // The first argument for BEGIN is the distance, in bytes, since the
            // previous BEGIN, or zero to indicate that MATCH_PREVIOUS_TRANSLATION will
            // not be used in this translation.
            let lookback_distance = vlq_decode_unsigned_str((*this).buffer.begin(), &raw mut temp_index);
            if lookback_distance != 0 {
                (*this).previous_index = (*this).index.wrapping_sub(1).wrapping_sub(lookback_distance as i32);
                // The previous BEGIN should specify zero as its lookback distance,
                // meaning it won't use MATCH_PREVIOUS_TRANSLATION.
            }
            (*this).ops_since_previous_index_was_updated = 1;
        } else if matches!(opcode, TranslationOpcode::MATCH_PREVIOUS_TRANSLATION) {
            let mut i: i32 = 0;
            while i < (*this).ops_since_previous_index_was_updated {
                Self::skip_opcode_and_its_operands_at_previous_index(this);
                i += 1;
            }
            (*this).ops_since_previous_index_was_updated = 0;
            opcode = Self::next_opcode_at_previous_index(this);
        } else {
            (*this).ops_since_previous_index_was_updated = (*this).ops_since_previous_index_was_updated.wrapping_add(1);
        }
        opcode
    }

    pub unsafe fn enter_begin_opcode(this: *mut Self) -> FrameCount {
        Self::next_opcode(this);
        Self::next_operand(this); // Skip lookback distance.
        let frame_count = Self::next_operand(this);
        let jsframe_count = Self::next_operand(this);
        FrameCount { total_frame_count: frame_count, js_frame_count: jsframe_count }
    }

    pub unsafe fn seek_next_js_frame(this: *mut Self) -> TranslationOpcode {
        while Self::has_next_opcode(this) {
            let opcode = Self::next_opcode(this);
            if is_translation_js_frame_opcode(opcode) {
                return opcode;
            } else {
                // Skip over operands to advance to the next opcode.
                Self::skip_operands(this, translation_opcode_operand_count(opcode));
            }
        }
        unreachable!()
    }

    pub unsafe fn seek_next_frame(this: *mut Self) -> TranslationOpcode {
        while Self::has_next_opcode(this) {
            let opcode = Self::next_opcode(this);
            if is_translation_frame_opcode(opcode) {
                return opcode;
            } else {
                // Skip over operands to advance to the next opcode.
                Self::skip_operands(this, translation_opcode_operand_count(opcode));
            }
        }
        unreachable!()
    }

    pub unsafe fn has_next_opcode(this: *const Self) -> bool {
        (*this).index < (*this).buffer.length() || (*this).remaining_ops_to_use_from_previous_translation > 1
    }

    pub unsafe fn skip_opcode_and_its_operands_at_previous_index(this: *mut Self) {
        let opcode = Self::next_opcode_at_previous_index(this);
        let mut count = translation_opcode_operand_count(opcode);
        while count != 0 {
            Self::next_unsigned_operand_at_previous_index(this);
            count = count.wrapping_sub(1);
        }
    }
}
