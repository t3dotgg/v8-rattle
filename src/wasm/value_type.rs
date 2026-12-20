// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/value-type.cc, src/wasm/value-type.h

use crate::experimental::redline::fast::scope::New;
use crate::lib::algorithm::count;
use crate::lib::array::array;
use crate::lib::compare::strong_ordering;
use crate::lib::ios::{dec, hex};
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{add_str_move, basic_string};
use crate::opaque::SharedFlagTag;
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_30, BIT_FIELD_SHIFT_30, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_9, BitFieldBool0U32,
    BitFieldBool1U32, BitFieldBool4U32, BitFieldExactness, BitFieldNullability, BitFieldRefTypeKind,
    BitFieldSharedFlag5, BitFieldTypeKind, BitFieldU32_30_2, BitFieldU32_9_21,
};
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::signature;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::codegen::signature::{Signature, SignatureBuilder, SignatureBuilderFunctionSig};
use crate::src::common::globals::{SYSTEM_POINTER_SIZE, TAGGED_SIZE, TAGGED_SIZE_LOG2, UINT32_SIZE};
use crate::src::wasm::signature_hashing::SignatureHasher;
use crate::src::wasm::wasm_constants::{
    ANY_REF_CODE, ARRAY_REF_CODE, CONT_REF_CODE, EQ_REF_CODE, EXN_REF_CODE, EXTERN_REF_CODE, F16_CODE, F32_CODE,
    F64_CODE, FIRST_HEAP_TYPE_CODE, FUNC_REF_CODE, I16_CODE, I31_REF_CODE, I32_CODE, I64_CODE, I8_CODE,
    LAST_HEAP_TYPE_CODE, NONE_CODE, NO_CONT_CODE, NO_EXN_CODE, NO_EXTERN_CODE, NO_FUNC_CODE, NO_WAITQUEUE_CODE,
    REF_CODE, REF_NULL_CODE, S128_CODE, STRING_REF_CODE, STRING_VIEW_ITER_CODE, STRING_VIEW_WTF16_CODE,
    STRING_VIEW_WTF8_CODE, STRUCT_REF_CODE, VOID_CODE, ValueTypeCode, WAITQUEUE_REF_CODE,
};
use crate::src::wasm::wasm_features::WasmEnabledFeatures;
use crate::src::zone::zone::Zone;
use crate::third_party::libc__::src::src::string::to_string_u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIndex {
    pub index: u32,
}

impl TypeIndex {
    // We intentionally don't define comparison operators here, because
    // different subclasses must not be compared to each other.

    pub const INVALID: u32 = !0;

    #[inline]
    pub unsafe fn valid(self) -> bool { self.index != Self::INVALID }

    #[inline]
    pub unsafe fn hash_value(self) -> usize { self.index as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleTypeIndex {
    pub base: TypeIndex,
}

impl ModuleTypeIndex {
    /// Can't use "=default" because the base class doesn't have operator<=>.
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.base.index == other.base.index }

    #[inline]
    pub unsafe fn cmp(self, other: Self) -> strong_ordering {
        if self.base.index < other.base.index {
            strong_ordering::LESS
        } else if self.base.index > other.base.index {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        }
    }

    #[inline]
    pub unsafe fn invalid() -> Self { Self { base: TypeIndex { index: TypeIndex::INVALID } } }
}

/// Used as the supertype for a type at the top of the type hierarchy.
pub const NO_SUPER_TYPE: ModuleTypeIndex = ModuleTypeIndex { base: TypeIndex { index: u32::MAX } };

pub const NO_TYPE: ModuleTypeIndex = NO_SUPER_TYPE;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalTypeIndex {
    pub base: TypeIndex,
}

impl CanonicalTypeIndex {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.base.index == other.base.index }

    #[inline]
    pub unsafe fn cmp(self, other: Self) -> strong_ordering {
        if self.base.index < other.base.index {
            strong_ordering::LESS
        } else if self.base.index > other.base.index {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        }
    }

    #[inline]
    pub unsafe fn invalid() -> Self { Self { base: TypeIndex { index: TypeIndex::INVALID } } }
}

#[inline]
pub unsafe fn print_type_index(oss: *mut basic_ostream, index: TypeIndex) -> *mut basic_ostream {
    basic_ostream::shl_u32(oss, index.index)
}

impl Nullability {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn nullability(number: u8) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Nullability {
    NonNullable = 0,
    Nullable = 1,
}

impl Exactness {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn exactness(number: u8) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Exactness {
    AnySubtype,
    Exact,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    Void,
    I32,
    I64,
    F32,
    F64,
    S128,
    I8,
    I16,
    F16,
    Ref,
    RefNull,
    Top,
    Bottom,
}

impl ValueKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn value_kind(number: u8) -> Self {
        if !matches!(number, 0..=12) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// 2 bits to coarsely classify ValueTypes.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypeKind {
    /// i32, etc. FOREACH_NUMERIC_VALUE_TYPE above.
    Numeric = 0,
    /// top, bottom, void. Have "SENTINEL" above.
    Sentinel = 2,
    /// anyref, eqref, funcref, etc. Have "REF" above.
    AbstractRef = 1,
    IndexedRef = 3,
}

impl TypeKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn type_kind(number: u8) -> Self {
        if !matches!(number, 0..=3) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RefTypeKind {
    Other = 0,
    Function = 1,
    Struct = 2,
    Array = 3,
    Cont = 4,
}

impl RefTypeKind {
    pub const LastValue: Self = Self::Cont;
}

impl RefTypeKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn ref_type_kind(number: u8) -> Self {
        if !matches!(number, 0..=4) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

const _: () = assert!(BitFieldTypeKind::MASK_TYPE_KIND == (BitFieldBool0U32::MASK_BOOL | BitFieldBool1U32::MASK_BOOL));

/// Useful for HeapTypes, whose "shared" bit is orthogonal to their kind.
pub const GENERIC_KIND_MASK: u32 =
    BitFieldU32_9_21::MASK_U32 | BitFieldRefTypeKind::MASK_REF_TYPE_KIND | BitFieldTypeKind::MASK_TYPE_KIND;

/// Useful for numeric types which are always considered "shared".
pub const NUMERIC_KIND_MASK: u32 = GENERIC_KIND_MASK | BitFieldSharedFlag5::MASK_SHARED_FLAG;

pub const NUMERIC_EXTRA_BITS: u32 = 32;

pub const NUMBER_OF_GENERIC_KINDS: u32 = 23;

pub const NUMBER_OF_NUMERIC_KINDS: u32 = 8;

pub const NUMBER_OF_STANDARD_TYPES: u32 = NUMBER_OF_GENERIC_KINDS + NUMBER_OF_NUMERIC_KINDS;

/// We define one enum with all non-indexed types, in a compact encoding
/// space. These enum values will equal the contents of the {PayloadField} for
/// the respective ValueTypes.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StandardType {
    Void,
    Top,
    Bottom,
    ExternString,
    NoCont,
    NoExn,
    NoExtern,
    NoFunc,
    NoWaitqueue,
    None,
    Func,
    Any,
    Extern,
    Exn,
    Cont,
    Waitqueue,
    Eq,
    Struct,
    Array,
    String,
    StringViewWtf8,
    StringViewWtf16,
    StringViewIter,
    I32,
    I64,
    F32,
    F64,
    S128,
    I8,
    I16,
    F16,
}

impl StandardType {
    /// i31 has no dedicated StandardType payload; it uses kNone + CanBeI31Field.
    pub const I31: Self = Self::None;
}

impl StandardType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn standard_type(number: u8) -> Self {
        if !matches!(number, 0..=30) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// We additionally define separate enums for generic and numeric types, so that
/// we can write exhaustive switch statements. These enums' values include
/// additional relevant bits in the {bit_field}s of the respective HeapTypes/
/// ValueTypes, so that certain checks can be expressed as bit field comparisons.
pub type GenericKind = u32;
pub mod generic_kind {
    pub const VOID: u32 = 2;
    pub const TOP: u32 = 514;
    pub const BOTTOM: u32 = 1026;
    pub const EXTERN_STRING: u32 = 1537;
    pub const NO_CONT: u32 = 2305;
    pub const NO_EXN: u32 = 2561;
    pub const NO_EXTERN: u32 = 3073;
    pub const NO_FUNC: u32 = 3649;
    pub const NO_WAITQUEUE: u32 = 4097;
    pub const NONE: u32 = 4609;
    pub const FUNC: u32 = 5185;
    pub const ANY: u32 = 5633;
    pub const EXTERN: u32 = 6145;
    pub const EXN: u32 = 6657;
    pub const CONT: u32 = 7425;
    pub const WAITQUEUE: u32 = 7681;
    pub const EQ: u32 = 8193;
    pub const STRUCT: u32 = 8833;
    pub const ARRAY: u32 = 9409;
    pub const STRING: u32 = 9729;
    pub const STRING_VIEW_WTF8: u32 = 10241;
    pub const STRING_VIEW_WTF16: u32 = 10753;
    pub const STRING_VIEW_ITER: u32 = 11265;
    pub const I31: u32 = 4625;
}

pub type NumericKind = u32;
pub mod numeric_kind {
    pub const I32: u32 = 11808;
    pub const I64: u32 = 12320;
    pub const F32: u32 = 12832;
    pub const F64: u32 = 13344;
    pub const S128: u32 = 13856;
    pub const I8: u32 = 14368;
    pub const I16: u32 = 14880;
    pub const F16: u32 = 15392;
}

/// Useful for dense lookup tables.
#[inline]
pub unsafe fn to_zero_based_index(kind: NumericKind) -> u32 {
    // Inside {StandardType}, generic types come first.
    const { assert!(StandardType::I32 as u32 >= NUMBER_OF_GENERIC_KINDS) };
    let raw = BitFieldU32_9_21::decode_u32_3::<{ BitFieldU32_9_21::MASK_U32 }, { BIT_FIELD_SHIFT_9 }>(kind);
    // TODO(manoskouk): We should consider adding bounds checks at use sites.
    raw.wrapping_sub(NUMBER_OF_GENERIC_KINDS)
}

#[inline]
pub unsafe fn is_null_kind(kind: GenericKind) -> bool {
    match kind {
        generic_kind::NO_CONT => return true,
        generic_kind::NO_EXN => return true,
        generic_kind::NO_EXTERN => return true,
        generic_kind::NO_FUNC => return true,
        generic_kind::NO_WAITQUEUE => return true,
        generic_kind::NONE => return true,
        _ => {}
    }
    false
}

/// {ValueTypeBase} shouldn't be used directly; code should be using one of
/// the subclasses. To enforce this, the public interface is limited to
/// type index agnostic getters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueTypeBase {
    pub bit_field: u32,
}

impl ValueTypeBase {
    pub const NUM_INDEX_BITS: i32 = BitFieldU32_9_21::SIZE;

    pub const IS_REF_BIT: u32 = BitFieldBool0U32::MASK_BOOL;

    pub const IS_NULLABLE_BIT: u32 = BitFieldNullability::MASK_NULLABILITY;

    pub const IS_SHARED_BIT: u32 = BitFieldSharedFlag5::MASK_SHARED_FLAG;

    pub const HAS_INDEX_BIT: u32 = BitFieldBool1U32::MASK_BOOL;

    pub const INDEX_BITS: u32 = BitFieldU32_9_21::MASK_U32;

    pub const INDEX_SHIFT: u32 = BIT_FIELD_SHIFT_9 as u32;

    #[inline]
    pub unsafe fn new() -> Self {
        Self::with_kind_generic_kind(
            generic_kind::VOID,
            Nullability::NonNullable,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        )
    }

    /// This is specifically for the needs of the decoder: sometimes we need to
    /// create the ValueType instance when we still only know the type index.
    /// Once we know more about the referenced type, this function updates those
    /// bits to their correct values.
    #[inline]
    pub unsafe fn populate(this: *mut Self, shared: StrongAlias<SharedFlagTag, bool>, kind: RefTypeKind) {
        let bits = BitFieldSharedFlag5::update::<{ BitFieldSharedFlag5::MASK_SHARED_FLAG }, { BIT_FIELD_SHIFT_5 }, 0>(
            (*this).bit_field,
            shared,
        );
        (*this).bit_field =
            BitFieldRefTypeKind::update::<{ BitFieldRefTypeKind::MASK_REF_TYPE_KIND }, 0, 0>(bits, kind);
    }

    #[inline]
    pub unsafe fn type_kind(self) -> TypeKind { BitFieldTypeKind::decode_type_kind(self.bit_field) }

    #[inline]
    pub unsafe fn has_index(self) -> bool { matches!(self.type_kind(), TypeKind::IndexedRef) }

    #[inline]
    pub unsafe fn is_sentinel(self) -> bool { matches!(self.type_kind(), TypeKind::Sentinel) }

    #[inline]
    pub unsafe fn is_numeric(self) -> bool { matches!(self.type_kind(), TypeKind::Numeric) }

    #[inline]
    pub unsafe fn is_abstract_ref(self) -> bool { matches!(self.type_kind(), TypeKind::AbstractRef) }

    /// Any kind of reference: abstract or indexed.
    #[inline]
    pub unsafe fn is_ref(self) -> bool { BitFieldBool0U32::decode::<{ BitFieldBool0U32::MASK_BOOL }>(self.bit_field) }

    #[inline]
    pub unsafe fn nullability(self) -> Nullability { BitFieldNullability::decode_nullability(self.bit_field) }

    #[inline]
    pub unsafe fn is_nullable(self) -> bool { self.is_ref() && !matches!(self.nullability(), Nullability::NonNullable) }

    #[inline]
    pub unsafe fn is_non_nullable(self) -> bool {
        self.is_ref() && matches!(self.nullability(), Nullability::NonNullable)
    }

    #[inline]
    pub unsafe fn exactness(self) -> Exactness { BitFieldExactness::decode_exactness(self.bit_field) }

    #[inline]
    pub unsafe fn is_exact(self) -> bool { matches!(self.exactness(), Exactness::Exact) }

    #[inline]
    pub unsafe fn can_be_i31(self) -> bool {
        BitFieldBool4U32::decode::<{ BitFieldBool4U32::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn is_shared(self) -> StrongAlias<SharedFlagTag, bool> {
        BitFieldSharedFlag5::decode_u32_7::<{ BitFieldSharedFlag5::MASK_SHARED_FLAG }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn ref_type_kind(self) -> RefTypeKind { BitFieldRefTypeKind::decode_ref_type_kind(self.bit_field) }

    #[inline]
    pub unsafe fn standard_type(self) -> StandardType {
        StandardType::standard_type(BitFieldU32_9_21::decode_u32_3::<
            { BitFieldU32_9_21::MASK_U32 },
            { BIT_FIELD_SHIFT_9 },
        >(self.bit_field) as u8)
    }

    #[inline]
    pub unsafe fn numeric_kind(self) -> NumericKind { self.bit_field & NUMERIC_KIND_MASK }

    #[inline]
    pub unsafe fn generic_kind(self) -> GenericKind {
        let mut mask = GENERIC_KIND_MASK;
        if matches!(self.standard_type(), StandardType::None) {
            mask |= BitFieldBool4U32::MASK_BOOL;
        }
        self.bit_field & mask
    }

    #[inline]
    pub unsafe fn is_bottom(self) -> bool {
        let bits = self.bit_field & GENERIC_KIND_MASK;
        bits == generic_kind::BOTTOM
    }

    #[inline]
    pub unsafe fn is_top(self) -> bool {
        let bits = self.bit_field & GENERIC_KIND_MASK;
        bits == generic_kind::TOP
    }

    #[inline]
    pub unsafe fn is_void(self) -> bool {
        let bits = self.bit_field & GENERIC_KIND_MASK;
        bits == generic_kind::VOID
    }

    #[inline]
    pub unsafe fn is_none_or_bottom(self) -> bool {
        let bits = self.bit_field & (GENERIC_KIND_MASK | BitFieldBool4U32::MASK_BOOL);
        bits == generic_kind::NONE || bits == generic_kind::BOTTOM
    }

    #[inline]
    pub unsafe fn is_string_view(self) -> bool {
        let bits = self.bit_field & GENERIC_KIND_MASK;
        bits == generic_kind::STRING_VIEW_WTF8
            || bits == generic_kind::STRING_VIEW_WTF16
            || bits == generic_kind::STRING_VIEW_ITER
    }

    #[inline]
    pub unsafe fn is_packed(self) -> bool {
        self.bit_field == numeric_kind::I8 || self.bit_field == numeric_kind::I16 || self.bit_field == numeric_kind::F16
    }

    #[inline]
    pub unsafe fn is_reference_to(self, type_: GenericKind) -> bool {
        self.is_abstract_ref() && self.generic_kind() == type_
    }

    #[inline]
    pub unsafe fn is_defaultable(self) -> bool { self.is_numeric() || self.is_nullable() }

    #[inline]
    pub unsafe fn is_uninhabited(self) -> bool {
        if self.is_bottom() {
            return true;
        }
        if self.is_defaultable() || self.can_be_i31() {
            return false;
        }
        if self.has_index() {
            return false;
        }
        // Non-nullable references to null types are uninhabitable.
        is_null_kind(self.generic_kind())
    }

    #[inline]
    pub unsafe fn use_wasm_null(self) -> bool {
        // TODO(jkummerow): Consider calling {wasm::IsSubtypeOf}.
        if self.has_index() {
            return true;
        }
        let ref_ = self.generic_kind();
        if ref_ == generic_kind::EXTERN {
            return false;
        }
        if ref_ == generic_kind::EXTERN_STRING {
            return false;
        }
        if ref_ == generic_kind::NO_EXTERN {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn is_none_type(self) -> bool {
        if !self.is_abstract_ref() {
            return false;
        }
        is_null_kind(self.generic_kind())
    }

    #[inline]
    pub unsafe fn value_kind_size_log2(self) -> u8 {
        if self.is_ref() {
            return TAGGED_SIZE_LOG2 as u8;
        }
        let index = to_zero_based_index(self.numeric_kind());
        *(VALUE_KIND_SIZE_LOG2.p() as *const u8).offset(index as isize)
    }
}

pub static VALUE_KIND_SIZE_LOG2: rt::Const<[u8; 8]> = rt::Const::new([2, 3, 2, 3, 4, 0, 1, 1]);

impl ValueTypeBase {
    #[inline]
    pub unsafe fn value_kind_size(self) -> u8 {
        if self.is_ref() {
            return TAGGED_SIZE as u8;
        }
        let index = to_zero_based_index(self.numeric_kind());
        *(VALUE_KIND_SIZE.p() as *const u8).offset(index as isize)
    }
}

pub static VALUE_KIND_SIZE: rt::Const<[u8; 8]> =
    rt::Const::new([1 << 2, 1 << 3, 1 << 2, 1 << 3, 1 << 4, 1 << 0, 1 << 1, 1 << 1]);

impl ValueTypeBase {
    #[inline]
    pub unsafe fn value_kind_full_size(self) -> i32 {
        if self.is_ref() {
            // Uncompressed pointer size.
            return SYSTEM_POINTER_SIZE;
        }
        self.value_kind_size() as i32
    }

    /// ************************** Machine-type related **************************
    #[inline]
    pub unsafe fn machine_type(self) -> MachineType {
        // TODO(jkummerow): Do any callers ever pass a sentinel here?
        if self.is_sentinel() {
            return MachineType::None_();
        }
        if self.is_ref() {
            return MachineType::AnyTagged();
        }
        let index = to_zero_based_index(self.numeric_kind());
        *(MACHINE_TYPE.p() as *const MachineType).offset(index as isize)
    }
}

pub static MACHINE_TYPE: rt::Const<[MachineType; 8]> = rt::Const::new([
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 },
    MachineType { representation: MachineRepresentation::Float32, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Float64, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Simd128, semantic: MachineSemantic::None },
    MachineType { representation: MachineRepresentation::Word8, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word16, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Float16, semantic: MachineSemantic::Number },
]);

impl ValueTypeBase {
    #[inline]
    pub unsafe fn machine_representation(self) -> MachineRepresentation { self.machine_type().representation() }

    /// ******************************** Encoding *********************************/
    /// Returns the first byte of this type's representation in the wasm binary
    /// format. Prioritizes shorthand encodings, e.g. FUNC_REF_CODE.
    #[inline]
    pub unsafe fn value_type_code(this: *const Self) -> ValueTypeCode {
        if (*this).is_numeric() {
            return Self::value_type_code_numeric(this);
        }
        if (*this).is_ref() && (*this).encoding_needs_heap_type() {
            return if (*this).is_nullable() { REF_NULL_CODE } else { REF_CODE };
        }
        Self::value_type_code_generic(this)
    }

    /// Returns true iff the heap type is needed to encode this type in the wasm
    /// binary format, taking into account available type shorthands.
    #[inline]
    pub unsafe fn encoding_needs_heap_type(self) -> bool {
        if self.has_index() {
            return true;
        }
        if !self.is_abstract_ref() {
            return false;
        }
        !self.is_nullable() || *StrongAlias::<SharedFlagTag, bool>::to_bool(&self.is_shared())
    }

    #[inline]
    pub unsafe fn encoding_needs_shared(self) -> bool {
        self.is_abstract_ref() && *StrongAlias::<SharedFlagTag, bool>::to_bool(&self.is_shared())
    }

    #[inline]
    pub unsafe fn encoding_needs_exact(self) -> bool { self.is_exact() }

    /// ***************************** Pretty-printing ****************************
    #[inline]
    pub unsafe fn short_name(self) -> i8 {
        if self.is_ref() {
            return if self.is_nullable() { b'n' as i8 } else { b'r' as i8 };
        }
        if self.is_sentinel() {
            if self.is_void() {
                return b'v' as i8;
            }
            if self.is_top() {
                return 92;
            }
            if self.is_bottom() {
                return b'*' as i8;
            }
            // Otherwise fall through to the DCHECK in {numeric_kind()}.
        }
        let index = to_zero_based_index(self.numeric_kind());
        *(NUMERIC_SHORT_NAME.p() as *const i8).offset(index as isize)
    }
}

pub static NUMERIC_SHORT_NAME: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"ilfdsbhp"));

impl ValueTypeBase {
    #[inline]
    pub unsafe fn is_valid(self) -> bool {
        const { assert!(StandardType::I32 as i32 > StandardType::Any as i32) };
        let payload =
            BitFieldU32_9_21::decode_u32_3::<{ BitFieldU32_9_21::MASK_U32 }, { BIT_FIELD_SHIFT_9 }>(self.bit_field);
        if self.is_numeric() {
            // For numeric types, everything outside the payload is fixed.
            if (self.bit_field & !BitFieldU32_9_21::MASK_U32) != NUMERIC_EXTRA_BITS {
                return false;
            }
            return payload >= NUMBER_OF_GENERIC_KINDS && payload < NUMBER_OF_STANDARD_TYPES;
        }
        if self.ref_type_kind() as u8 > RefTypeKind::LastValue as u8 {
            return false;
        }
        if self.can_be_i31() && !self.is_ref() {
            return false;
        }
        if !self.has_index() {
            // Generic types must be part of the predefined set.
            if payload >= NUMBER_OF_GENERIC_KINDS {
                return false;
            }
            // Only indexed types can be exact.
            if self.is_exact() {
                return false;
            }
        }
        // Both generic and indexed ref types must leave the reserved bits free.
        BitFieldU32_30_2::decode_u32_3::<{ BIT_FIELD_MASK_30 }, { BIT_FIELD_SHIFT_30 }>(self.bit_field) == 0
    }

    #[inline]
    pub unsafe fn raw_bit_field(self) -> u32 { self.bit_field }

    #[inline]
    pub unsafe fn hash_value(self) -> usize { self.bit_field as usize }

    /// ************************ Incremental transition ***************************/
    /// The following methods are deprecated. Their usage should be replaced.
    #[inline]
    pub unsafe fn primitive(kind: ValueKind) -> Self {
        match kind {
            ValueKind::I32 => Self::with_kind(numeric_kind::I32),
            ValueKind::I64 => Self::with_kind(numeric_kind::I64),
            ValueKind::F32 => Self::with_kind(numeric_kind::F32),
            ValueKind::F64 => Self::with_kind(numeric_kind::F64),
            ValueKind::S128 => Self::with_kind(numeric_kind::S128),
            ValueKind::I8 => Self::with_kind(numeric_kind::I8),
            ValueKind::I16 => Self::with_kind(numeric_kind::I16),
            ValueKind::F16 => Self::with_kind(numeric_kind::F16),
            ValueKind::Void => Self::with_kind_generic_kind(
                generic_kind::VOID,
                Nullability::NonNullable,
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            ),
            ValueKind::Ref | ValueKind::RefNull | ValueKind::Top | ValueKind::Bottom => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn kind(self) -> ValueKind {
        if self.is_numeric() {
            match self.numeric_kind() {
                numeric_kind::I32 => return ValueKind::I32,
                numeric_kind::I64 => return ValueKind::I64,
                numeric_kind::F32 => return ValueKind::F32,
                numeric_kind::F64 => return ValueKind::F64,
                numeric_kind::S128 => return ValueKind::S128,
                numeric_kind::I8 => return ValueKind::I8,
                numeric_kind::I16 => return ValueKind::I16,
                numeric_kind::F16 => return ValueKind::F16,
                _ => {}
            }
            unreachable!();
        }
        if self.is_top() {
            return ValueKind::Top;
        }
        if self.is_bottom() {
            return ValueKind::Bottom;
        }
        if self.is_void() {
            return ValueKind::Void;
        }
        if self.is_nullable() { ValueKind::RefNull } else { ValueKind::Ref }
    }

    #[inline]
    pub unsafe fn with_bit_field(bit_field: u32) -> Self { Self { bit_field } }

    #[inline]
    pub unsafe fn with_kind(kind: NumericKind) -> Self { Self { bit_field: kind } }

    #[inline]
    pub unsafe fn with_kind_generic_kind(
        kind: GenericKind,
        nullable: Nullability,
        is_shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        Self {
            bit_field: kind
                | BitFieldNullability::encode_nullability(nullable)
                | BitFieldBool4U32::encode_bool::<{ BIT_FIELD_SHIFT_4 }>(
                    kind == generic_kind::I31 || kind == generic_kind::EQ || kind == generic_kind::ANY,
                )
                | BitFieldSharedFlag5::encode_4::<{ BIT_FIELD_SHIFT_5 }>(is_shared),
        }
    }

    #[inline]
    pub unsafe fn with_index(
        index: TypeIndex,
        nullable: Nullability,
        exact: Exactness,
        shared: StrongAlias<SharedFlagTag, bool>,
        ref_type_kind: RefTypeKind,
    ) -> Self {
        let this = Self {
            bit_field: BitFieldTypeKind::encode_type_kind(TypeKind::IndexedRef)
                | BitFieldNullability::encode_nullability(nullable)
                | BitFieldExactness::encode_exactness(exact)
                | BitFieldSharedFlag5::encode_4::<{ BIT_FIELD_SHIFT_5 }>(shared)
                | BitFieldRefTypeKind::encode_ref_type_kind(ref_type_kind)
                | BitFieldU32_9_21::encode_u32::<{ BitFieldU32_9_21::MAX }, { BIT_FIELD_SHIFT_9 }>(index.index),
        };
        // We shouldn't need this, but experience has shown that having an extra
        // "safety net" here is valuable every now and then.
        check!(
            BitFieldU32_9_21::is_valid::<{ BitFieldU32_9_21::MAX }>(index.index),
            c"value_type_impl::PayloadField::is_valid(index.index)"
        );
        this
    }

    #[inline]
    pub unsafe fn raw_index(self) -> TypeIndex {
        let mut v = rt::room!(TypeIndex);
        v.index =
            BitFieldU32_9_21::decode_u32_3::<{ BitFieldU32_9_21::MASK_U32 }, { BIT_FIELD_SHIFT_9 }>(self.bit_field);
        v
    }
}

/// A HeapType is like a ValueType where {is_numeric()} is known to be false
/// and the value of {is_nullable()} is ignored.
/// Uses module-specific type indices.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapType {
    pub base: ValueTypeBase,
}

impl HeapType {
    #[inline]
    pub unsafe fn generic(kind: GenericKind, shared: StrongAlias<SharedFlagTag, bool>) -> Self {
        Self { base: ValueTypeBase::with_kind_generic_kind(kind, Nullability::Nullable, shared) }
    }

    #[inline]
    pub unsafe fn index(
        index: ModuleTypeIndex,
        shared: StrongAlias<SharedFlagTag, bool>,
        kind: RefTypeKind,
        exact: Exactness,
    ) -> Self {
        Self { base: ValueTypeBase::with_index(index.base, Nullability::Nullable, exact, shared, kind) }
    }

    #[inline]
    pub unsafe fn from_bits(bits: u32) -> Self {
        let type_ = Self { base: ValueTypeBase::with_bit_field(bits) };
        type_
    }

    #[inline]
    pub unsafe fn from_code(code: u8, is_shared: StrongAlias<SharedFlagTag, bool>) -> Self {
        let first = FIRST_HEAP_TYPE_CODE;
        let last = LAST_HEAP_TYPE_CODE;
        if code < first || code > last {
            return Self::generic(generic_kind::BOTTOM, StrongAlias::<SharedFlagTag, bool>::from_move(false));
        }
        Self::generic(
            *array::<GenericKind, 27>::index_const(LOOKUP_TABLE.p(), (code as i32 - first as i32) as usize),
            is_shared,
        )
    }
}

pub static LOOKUP_TABLE: rt::Const<array<GenericKind, 27>> = rt::Const::new(array::<GenericKind, 27> {
    __elems: [
        generic_kind::NO_WAITQUEUE,
        generic_kind::WAITQUEUE,
        generic_kind::BOTTOM,
        generic_kind::BOTTOM,
        generic_kind::BOTTOM,
        generic_kind::STRING_VIEW_WTF16,
        generic_kind::STRING_VIEW_ITER,
        generic_kind::BOTTOM,
        generic_kind::BOTTOM,
        generic_kind::BOTTOM,
        generic_kind::BOTTOM,
        generic_kind::STRING_VIEW_WTF8,
        generic_kind::STRING,
        generic_kind::CONT,
        generic_kind::EXN,
        generic_kind::ARRAY,
        generic_kind::STRUCT,
        generic_kind::I31,
        generic_kind::EQ,
        generic_kind::ANY,
        generic_kind::EXTERN,
        generic_kind::FUNC,
        generic_kind::NONE,
        generic_kind::NO_EXTERN,
        generic_kind::NO_FUNC,
        generic_kind::NO_EXN,
        generic_kind::NO_CONT,
    ],
});

impl HeapType {
    #[inline]
    pub unsafe fn as_exact(self, exact: Exactness) -> Self {
        Self {
            base: ValueTypeBase::with_bit_field(BitFieldExactness::update_exactness(self.base.raw_bit_field(), exact)),
        }
    }

    #[inline]
    pub unsafe fn as_can_be_i31(self, can_be_i31: bool) -> Self {
        Self {
            base: ValueTypeBase::with_bit_field(BitFieldBool4U32::update::<
                { BitFieldBool4U32::MASK_BOOL },
                { BIT_FIELD_SHIFT_4 },
                0,
            >(self.base.raw_bit_field(), can_be_i31)),
        }
    }

    #[inline]
    pub unsafe fn as_non_i31(self) -> Self { self.as_can_be_i31(false) }

    #[inline]
    pub unsafe fn code(this: *const Self) -> i32 {
        if (*this).base.has_index() {
            return (*this).ref_index().base.index as i32;
        }
        // Value type codes represent the first byte of the LEB128 encoding. To get
        // the int32 represented by a code, we sign-extend it from 7 to 32 bits.
        -128 | ValueTypeBase::value_type_code_generic(this as *const ValueTypeBase) as i32
    }

    #[inline]
    pub unsafe fn ref_index(self) -> ModuleTypeIndex { ModuleTypeIndex { base: self.base.raw_index() } }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        let mask = !BitFieldBool0U32::MASK_BOOL & !BitFieldNullability::MASK_NULLABILITY;
        (self.base.bit_field & mask) == (other.base.bit_field & mask)
    }

    /// ***************************** Pretty-printing ****************************
    #[inline]
    pub unsafe fn name(ret: *mut basic_string<i8>, this: *const Self) {
        if (*this).base.has_index() {
            if (*this).base.is_exact() {
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str_move(ret, c"exact ".as_ptr(), {
                        to_string_u32(t.p(), (*this).base.raw_index().index);
                        t.live()
                    });
                }
                return;
            }
            to_string_u32(ret, (*this).base.raw_index().index);
            return;
        }
        ValueTypeBase::generic_heaptype_name(ret, this as *const ValueTypeBase);
    }
}

/// Uses module-specific type indices.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueType {
    pub base: ValueTypeBase,
}

impl ValueType {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: ValueTypeBase::new() } }
}

impl New for ValueType {
    #[inline(always)]
    unsafe fn new() -> Self { ValueType::new() }
}

impl ValueType {
    #[inline]
    pub unsafe fn primitive(kind: NumericKind) -> Self { Self { base: ValueTypeBase::with_kind(kind) } }

    #[inline]
    pub unsafe fn generic(kind: GenericKind, nullable: Nullability, shared: StrongAlias<SharedFlagTag, bool>) -> Self {
        Self { base: ValueTypeBase::with_kind_generic_kind(kind, nullable, shared) }
    }

    pub unsafe fn generic_plain(p0: GenericKind, p1: u8, p2: u8) -> Self {
        Self::generic(p0, Nullability::nullability(p1), rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn ref_module_type_index(
        index: ModuleTypeIndex,
        shared: StrongAlias<SharedFlagTag, bool>,
        kind: RefTypeKind,
    ) -> Self {
        Self {
            base: ValueTypeBase::with_index(index.base, Nullability::NonNullable, Exactness::AnySubtype, shared, kind),
        }
    }

    #[inline]
    pub unsafe fn ref_(type_: HeapType) -> Self { Self { base: type_.base }.as_non_null() }

    #[inline]
    pub unsafe fn ref_null_module_type_index(
        index: ModuleTypeIndex,
        shared: StrongAlias<SharedFlagTag, bool>,
        kind: RefTypeKind,
    ) -> Self {
        Self { base: ValueTypeBase::with_index(index.base, Nullability::Nullable, Exactness::AnySubtype, shared, kind) }
    }

    #[inline]
    pub unsafe fn ref_null(type_: HeapType) -> Self { Self { base: type_.base }.as_nullable(Nullability::Nullable) }

    #[inline]
    pub unsafe fn ref_maybe_null_module_type_index(
        index: ModuleTypeIndex,
        nullable: Nullability,
        shared: StrongAlias<SharedFlagTag, bool>,
        kind: RefTypeKind,
    ) -> Self {
        Self { base: ValueTypeBase::with_index(index.base, nullable, Exactness::AnySubtype, shared, kind) }
    }

    #[inline]
    pub unsafe fn ref_maybe_null(type_: HeapType, nullable: Nullability) -> Self {
        Self { base: type_.base }.as_nullable(nullable)
    }

    #[inline]
    pub unsafe fn from_raw_bit_field(bits: u32) -> Self { Self { base: ValueTypeBase::with_bit_field(bits) } }

    #[inline]
    pub unsafe fn as_non_null(self) -> Self { self.as_nullable(Nullability::NonNullable) }

    #[inline]
    pub unsafe fn as_nullable(self, nullable: Nullability) -> Self {
        Self {
            base: ValueTypeBase::with_bit_field(BitFieldNullability::update_nullability(
                self.base.raw_bit_field(),
                nullable,
            )),
        }
    }

    #[inline]
    pub unsafe fn as_exact(self, exact: Exactness) -> Self {
        Self {
            base: ValueTypeBase::with_bit_field(BitFieldExactness::update_exactness(self.base.raw_bit_field(), exact)),
        }
    }

    #[inline]
    pub unsafe fn as_exact_if_indexed(self, exact: Exactness) -> Self {
        if !self.base.has_index() {
            return self;
        }
        self.as_exact(exact)
    }

    /// This will be replaced by direct calls to {as_exact} once the proposal
    /// has shipped by default and the flag is removed.
    #[inline]
    pub unsafe fn as_exact_if_enabled(self, enabled: WasmEnabledFeatures, exact: Exactness) -> Self {
        if !enabled.has_custom_descriptors() {
            return self;
        }
        self.as_exact(exact)
    }

    #[inline]
    pub unsafe fn as_can_be_i31(self, can_be_i31: bool) -> Self {
        Self {
            base: ValueTypeBase::with_bit_field(BitFieldBool4U32::update::<
                { BitFieldBool4U32::MASK_BOOL },
                { BIT_FIELD_SHIFT_4 },
                0,
            >(self.base.raw_bit_field(), can_be_i31)),
        }
    }

    #[inline]
    pub unsafe fn as_non_i31(self) -> Self { self.as_can_be_i31(false) }

    #[inline]
    pub unsafe fn as_non_shared(self) -> Self {
        if !self.base.is_ref() {
            return self;
        }
        Self {
            base: ValueTypeBase::with_bit_field(BitFieldSharedFlag5::update::<
                { BitFieldSharedFlag5::MASK_SHARED_FLAG },
                { BIT_FIELD_SHIFT_5 },
                0,
            >(
                self.base.raw_bit_field(),
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            )),
        }
    }

    #[inline]
    pub unsafe fn unpacked(self) -> Self {
        if self.base.bit_field == numeric_kind::I8 || self.base.bit_field == numeric_kind::I16 {
            return Self::primitive(numeric_kind::I32);
        }
        if self.base.bit_field == numeric_kind::F16 {
            return Self::primitive(numeric_kind::F32);
        }
        self
    }

    /// For incremental transition:
    #[inline]
    pub unsafe fn primitive_value_kind(kind: ValueKind) -> Self { Self { base: ValueTypeBase::primitive(kind) } }

    #[inline]
    pub unsafe fn for_(type_: MachineType) -> Self {
        match type_.representation() {
            MachineRepresentation::Word8 | MachineRepresentation::Word16 | MachineRepresentation::Word32 => {
                Self::primitive(numeric_kind::I32)
            }
            MachineRepresentation::Word64 => Self::primitive(numeric_kind::I64),
            MachineRepresentation::Float32 => Self::primitive(numeric_kind::F32),
            MachineRepresentation::Float64 => Self::primitive(numeric_kind::F64),
            MachineRepresentation::TaggedPointer => Self::generic(
                generic_kind::ANY,
                Nullability::Nullable,
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            ),
            MachineRepresentation::Simd128 => Self::primitive(numeric_kind::S128),
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.base.bit_field == other.base.bit_field }

    #[inline]
    pub unsafe fn heap_type(self) -> HeapType { HeapType { base: self.base } }

    #[inline]
    pub unsafe fn ref_index(self) -> ModuleTypeIndex { ModuleTypeIndex { base: self.base.raw_index() } }
}

/// Uses canonicalized type indices.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalValueType {
    pub base: ValueTypeBase,
}

impl CanonicalValueType {
    #[inline]
    pub unsafe fn ref_(index: CanonicalTypeIndex, shared: StrongAlias<SharedFlagTag, bool>, kind: RefTypeKind) -> Self {
        Self {
            base: ValueTypeBase::with_index(index.base, Nullability::NonNullable, Exactness::AnySubtype, shared, kind),
        }
    }

    /// Technically this should take a "CanonicalHeapType", but we don't have
    /// that class because there's not enough use case for it.
    #[inline]
    pub unsafe fn ref_maybe_null(type_: Self, nullable: Nullability) -> Self {
        Self {
            base: ValueTypeBase::with_bit_field(BitFieldNullability::update_nullability(
                type_.base.raw_bit_field(),
                nullable,
            )),
        }
    }

    #[inline]
    pub unsafe fn from_raw_bit_field(bits: u32) -> Self { Self { base: ValueTypeBase::with_bit_field(bits) } }

    #[inline]
    pub unsafe fn as_exact(self, exact: Exactness) -> Self {
        Self {
            base: ValueTypeBase::with_bit_field(BitFieldExactness::update_exactness(self.base.raw_bit_field(), exact)),
        }
    }

    /// This will be replaced by direct calls to {as_exact} once the proposal
    /// has shipped by default and the flag is removed.
    #[inline]
    pub unsafe fn as_exact_if_enabled(self, enabled: WasmEnabledFeatures, exact: Exactness) -> Self {
        if !enabled.has_custom_descriptors() {
            return self;
        }
        self.as_exact(exact)
    }

    #[inline]
    pub unsafe fn ref_index(self) -> CanonicalTypeIndex { CanonicalTypeIndex { base: self.base.raw_index() } }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.base.bit_field == other.base.bit_field }

    /// For hashing everything except the index.
    #[inline]
    pub unsafe fn all_bits_without_index(self) -> u32 { self.base.bit_field & !ValueTypeBase::INDEX_BITS }

    /// For checking equality of everything except the index.
    #[inline]
    pub unsafe fn is_equal_except_index(self, other: Self) -> bool {
        self.all_bits_without_index() == other.all_bits_without_index()
    }

    #[inline]
    pub unsafe fn is_function_type(self) -> bool { matches!(self.base.ref_type_kind(), RefTypeKind::Function) }
}

impl ValueType {
    #[inline]
    pub unsafe fn canonicalize(self, index: CanonicalTypeIndex) -> CanonicalValueType {
        CanonicalValueType {
            base: ValueTypeBase::with_bit_field(BitFieldU32_9_21::update_u32_u32::<
                { BitFieldU32_9_21::MASK_U32 },
                { BitFieldU32_9_21::MAX },
                { BIT_FIELD_SHIFT_9 },
            >(self.base.raw_bit_field(), index.base.index)),
        }
    }
}

/// Non-indexed types. We use them for global constants; they have the
/// specific characteristic that they can be compared and implicitly converted
/// to both HeapTypes/ValueTypes and CanonicalValueTypes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndependentValueType {
    pub base: ValueTypeBase,
}

impl IndependentValueType {
    #[inline]
    pub unsafe fn to_value_type(self) -> ValueType { ValueType { base: self.base } }

    #[inline]
    pub unsafe fn to_canonical_value_type(self) -> CanonicalValueType { CanonicalValueType { base: self.base } }

    /// Implicit conversions aren't enough when the IndependentValueType is the
    /// left-hand side.
    #[inline]
    pub unsafe fn eq(self, b: ValueType) -> bool { self.base.raw_bit_field() == b.base.raw_bit_field() }

    #[inline]
    pub unsafe fn eq_canonical_value_type(self, b: CanonicalValueType) -> bool {
        self.base.raw_bit_field() == b.base.raw_bit_field()
    }

    #[inline]
    pub unsafe fn new(bit_field: u32) -> Self { Self { base: ValueTypeBase::with_bit_field(bit_field) } }

    #[inline]
    pub unsafe fn with_kind(
        kind: GenericKind,
        nullable: Nullability,
        shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        Self { base: ValueTypeBase::with_kind_generic_kind(kind, nullable, shared) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndependentHeapType {
    pub base: IndependentValueType,
}

impl IndependentHeapType {
    #[inline]
    pub unsafe fn with_kind(
        kind: GenericKind,
        nullable: Nullability,
        shared: StrongAlias<SharedFlagTag, bool>,
    ) -> Self {
        Self { base: IndependentValueType::with_kind(kind, nullable, shared) }
    }

    #[inline]
    pub unsafe fn as_non_null(self) -> Self {
        Self::new(BitFieldNullability::update_nullability(self.base.base.raw_bit_field(), Nullability::NonNullable))
    }

    #[inline]
    pub unsafe fn as_can_be_i31(self, can_be_i31: bool) -> Self {
        Self::new(BitFieldBool4U32::update::<{ BitFieldBool4U32::MASK_BOOL }, { BIT_FIELD_SHIFT_4 }, 0>(
            self.base.base.raw_bit_field(),
            can_be_i31,
        ))
    }

    #[inline]
    pub unsafe fn as_non_i31(self) -> Self { self.as_can_be_i31(false) }

    #[inline]
    pub unsafe fn heap_type(self) -> HeapType { HeapType { base: self.base.base } }

    #[inline]
    pub unsafe fn to_heap_type(self) -> HeapType { HeapType { base: self.base.base } }

    #[inline]
    pub unsafe fn new(bit_field: u32) -> Self { Self { base: IndependentValueType::new(bit_field) } }
}

// TODO(jkummerow): See how many of these ValueKind-based helpers we can
// replace with ValueType methods.

#[inline]
pub unsafe fn is_reference(kind: ValueKind) -> bool { matches!(kind, ValueKind::Ref | ValueKind::RefNull) }

#[inline]
pub unsafe fn value_kind_size_log2(kind: ValueKind) -> i32 {
    let size_log_2 = *(VALUE_KIND_SIZE_LOG2_VALUE_KIND_SIZE_LOG2.p() as *const i8).offset(kind as isize) as i32;
    size_log_2
}

pub static VALUE_KIND_SIZE_LOG2_VALUE_KIND_SIZE_LOG2: rt::Const<[i8; 13]> =
    rt::Const::new([-1, 2, 3, 2, 3, 4, 0, 1, 1, TAGGED_SIZE_LOG2 as i8, TAGGED_SIZE_LOG2 as i8, -1, -1]);

#[inline]
pub unsafe fn value_kind_size(kind: ValueKind) -> i32 {
    let size = *(ELEMENT_SIZE.p() as *const i8).offset(kind as isize) as i32;
    size
}

pub static ELEMENT_SIZE: rt::Const<[i8; 13]> = rt::Const::new([-1, 4, 8, 4, 8, 16, 1, 2, 2, 4, 4, -1, -1]);

#[inline]
pub unsafe fn value_kind_full_size(kind: ValueKind) -> i32 {
    if is_reference(kind) {
        // Uncompressed pointer size.
        return SYSTEM_POINTER_SIZE;
    }
    value_kind_size(kind)
}

#[inline]
pub unsafe fn name(kind: ValueKind) -> *const i8 { *(KIND_NAME.p() as *const *const i8).offset(kind as isize) }

pub static KIND_NAME: rt::Const<[*const i8; 13]> = rt::Const::new([
    c"<void>".as_ptr(),
    c"i32".as_ptr(),
    c"i64".as_ptr(),
    c"f32".as_ptr(),
    c"f64".as_ptr(),
    c"v128".as_ptr(),
    c"i8".as_ptr(),
    c"i16".as_ptr(),
    c"f16".as_ptr(),
    c"ref".as_ptr(),
    c"ref null".as_ptr(),
    c"<top>".as_ptr(),
    c"<bot>".as_ptr(),
]);

#[inline]
pub unsafe fn is_packed(kind: ValueKind) -> bool { matches!(kind, ValueKind::I8 | ValueKind::I16 | ValueKind::F16) }

#[inline]
pub unsafe fn unpacked(kind: ValueKind) -> ValueKind {
    if is_packed(kind) { if matches!(kind, ValueKind::F16) { ValueKind::F32 } else { ValueKind::I32 } } else { kind }
}

const _: () =
    assert!(size_of::<ValueTypeBase>() <= UINT32_SIZE as usize, "ValueType is small and can be passed by value");

/// Output operator, useful for DCHECKS and others.
#[inline]
pub unsafe fn print_value_type(oss: *mut basic_ostream, type_: ValueType) -> *mut basic_ostream {
    rt::temp!(t, basic_string<i8>);
    ValueTypeBase::name(t.p(), &raw const type_.base);
    basic_ostream::shl_2(
        print_str(
            basic_ostream::shl_u32(
                basic_ostream::shl_2(print_str(print_string(oss, t.live()), c" (raw=0x".as_ptr()), Some(hex)),
                type_.base.raw_bit_field(),
            ),
            c")".as_ptr(),
        ),
        Some(dec),
    )
}

impl PrintOpcode<ValueType> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(oss: Self, type_: ValueType) -> Self { print_value_type(oss, type_) }
}

/// Precomputed primitive types.
pub const WASM_I32: IndependentValueType = IndependentValueType { base: ValueTypeBase { bit_field: 11808 } };

pub static WASM_I32_STATIC: rt::Const<IndependentValueType> = rt::Const::new(WASM_I32);

pub const WASM_I64: IndependentValueType = IndependentValueType { base: ValueTypeBase { bit_field: 12320 } };

pub static WASM_I64_STATIC: rt::Const<IndependentValueType> = rt::Const::new(WASM_I64);

pub const WASM_F32: IndependentValueType = IndependentValueType { base: ValueTypeBase { bit_field: 12832 } };

pub static WASM_F32_STATIC: rt::Const<IndependentValueType> = rt::Const::new(WASM_F32);

pub const WASM_F64: IndependentValueType = IndependentValueType { base: ValueTypeBase { bit_field: 13344 } };

pub static WASM_F64_STATIC: rt::Const<IndependentValueType> = rt::Const::new(WASM_F64);

pub const WASM_S128: IndependentValueType = IndependentValueType { base: ValueTypeBase { bit_field: 13856 } };

pub static WASM_S128_STATIC: rt::Const<IndependentValueType> = rt::Const::new(WASM_S128);

pub const WASM_I8: IndependentValueType = IndependentValueType { base: ValueTypeBase { bit_field: 14368 } };

pub const WASM_I16: IndependentValueType = IndependentValueType { base: ValueTypeBase { bit_field: 14880 } };

pub const WASM_VOID: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 2 } } };

/// The abstract top type (super type of all other types).
pub const WASM_TOP: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 518 } } };

pub static WASM_TOP_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_TOP);

pub const WASM_BOTTOM: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 1026 } } };

pub static WASM_BOTTOM_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_BOTTOM);

/// Established reference-type and wasm-gc proposal shorthands.
pub const WASM_FUNC_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 5189 } } };

pub static WASM_FUNC_REF_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_FUNC_REF);

pub const WASM_ANY_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 5653 } } };

pub static WASM_ANY_REF_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_ANY_REF);

pub const WASM_SHARED_ANY_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 5685 } } };

pub const WASM_EXTERN_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 6149 } } };

pub static WASM_EXTERN_REF_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_EXTERN_REF);

pub const WASM_SHARED_EXTERN_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 6181 } } };

pub const WASM_EXN_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 6661 } } };

pub static WASM_EXN_REF_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_EXN_REF);

pub const WASM_EQ_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 8213 } } };

pub static WASM_EQ_REF_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_EQ_REF);

pub const WASM_SHARED_EQ_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 8245 } } };

pub static WASM_SHARED_EQ_REF_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_SHARED_EQ_REF);

pub const WASM_I31_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 4629 } } };

pub static WASM_I31_REF_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_I31_REF);

pub const WASM_REF_I31: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 4625 } } };

pub static WASM_REF_I31_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_REF_I31);

pub const WASM_STRUCT_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 8837 } } };

pub static WASM_STRUCT_REF_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_STRUCT_REF);

pub const WASM_ARRAY_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 9413 } } };

pub static WASM_ARRAY_REF_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_ARRAY_REF);

/// Exceptionally, the default waitqueue type is shared, because unshared
/// waitqueues do not exist.
pub const WASM_WAITQUEUE_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 7717 } } };

pub static WASM_WAITQUEUE_REF_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_WAITQUEUE_REF);

pub const WASM_NULL_WAITQUEUE_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 4133 } } };

pub static WASM_NULL_WAITQUEUE_REF_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_NULL_WAITQUEUE_REF);

pub const WASM_STRING_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 9733 } } };

pub const WASM_REF_STRING: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 9729 } } };

pub const WASM_REF_NULL_EXTERN_STRING: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 1541 } } };

pub static WASM_REF_NULL_EXTERN_STRING_STATIC: rt::Const<IndependentHeapType> =
    rt::Const::new(WASM_REF_NULL_EXTERN_STRING);

pub const WASM_REF_EXTERN_STRING: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 1537 } } };

pub static WASM_REF_EXTERN_STRING_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_REF_EXTERN_STRING);

pub const WASM_REF_NULL_SHARED_EXTERN_STRING: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 1573 } } };

pub static WASM_REF_NULL_SHARED_EXTERN_STRING_STATIC: rt::Const<IndependentHeapType> =
    rt::Const::new(WASM_REF_NULL_SHARED_EXTERN_STRING);

pub const WASM_REF_SHARED_EXTERN_STRING: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 1569 } } };

pub static WASM_REF_SHARED_EXTERN_STRING_STATIC: rt::Const<IndependentHeapType> =
    rt::Const::new(WASM_REF_SHARED_EXTERN_STRING);

pub const WASM_STRING_VIEW_WTF8: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 10241 } } };

pub const WASM_STRING_VIEW_WTF16: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 10753 } } };

pub const WASM_STRING_VIEW_ITER: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 11265 } } };

pub const WASM_NULL_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 4613 } } };

pub static WASM_NULL_REF_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_NULL_REF);

pub const WASM_SHARED_NULL_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 4645 } } };

pub const WASM_REF_NONE: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 4609 } } };

pub static WASM_REF_NONE_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_REF_NONE);

pub const WASM_NULL_EXTERN_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 3077 } } };

pub static WASM_NULL_EXTERN_REF_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_NULL_EXTERN_REF);

pub const WASM_NULL_EXN_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 2565 } } };

pub const WASM_NULL_FUNC_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 3653 } } };

pub static WASM_NULL_FUNC_REF_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_NULL_FUNC_REF);

pub const WASM_CONT_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 7429 } } };

pub static WASM_CONT_REF_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_CONT_REF);

pub const WASM_NULL_CONT_REF: IndependentHeapType =
    IndependentHeapType { base: IndependentValueType { base: ValueTypeBase { bit_field: 2309 } } };

pub static WASM_NULL_CONT_REF_STATIC: rt::Const<IndependentHeapType> = rt::Const::new(WASM_NULL_CONT_REF);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalSig {
    pub base: Signature<CanonicalValueType>,
    /// These fields are initialized by `Builder::Get()` and never modified
    /// afterwards. We cannot make them `const` for technical reasons (this would
    /// require a `const_cast` which would be UB).
    pub signature_hash: usize,
    pub index: CanonicalTypeIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalSigBuilder {
    pub base: SignatureBuilder<CanonicalSig, CanonicalValueType>,
}

impl CanonicalSigBuilder {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, return_count: usize, parameter_count: usize) -> Self {
        Self { base: SignatureBuilder::<CanonicalSig, CanonicalValueType>::new(zone, return_count, parameter_count) }
    }
}

impl CanonicalSig {
    #[inline]
    pub unsafe fn new(return_count: usize, parameter_count: usize, reps: *const CanonicalValueType) -> Self {
        Self {
            base: Signature::<CanonicalValueType>::new(return_count, parameter_count, reps),
            signature_hash: 0,
            index: rt::room!(CanonicalTypeIndex),
        }
    }

    #[inline]
    pub unsafe fn signature_hash(this: *const Self) -> usize { (*this).signature_hash }

    #[inline]
    pub unsafe fn index(this: *const Self) -> CanonicalTypeIndex { (*this).index }
}

impl signature::New<CanonicalValueType> for CanonicalSig {
    #[inline(always)]
    unsafe fn new(return_count: usize, parameter_count: usize, reps: *const CanonicalValueType) -> Self {
        CanonicalSig::new(return_count, parameter_count, reps)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadType {
    pub val: LoadTypeValue,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LoadTypeValue {
    I32Load,
    I32Load8S,
    I32Load8U,
    I32Load16S,
    I32Load16U,
    I64Load,
    I64Load8S,
    I64Load8U,
    I64Load16S,
    I64Load16U,
    I64Load32S,
    I64Load32U,
    F32LoadF16,
    F32Load,
    F64Load,
    S128Load,
}

impl LoadType {
    /// Allow implicit conversion of the enum value to this wrapper.
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn new(val: LoadTypeValue) -> Self { Self { val } }

    #[inline]
    pub unsafe fn value(self) -> LoadTypeValue { self.val }

    #[inline]
    pub unsafe fn size_log_2(self) -> u8 { *(LOAD_SIZE_LOG2.p() as *const u8).offset(self.val as isize) }

    #[inline]
    pub unsafe fn size(self) -> u8 { *(LOAD_SIZE.p() as *const u8).offset(self.val as isize) }

    #[inline]
    pub unsafe fn value_type(self) -> ValueType { *(VALUE_TYPE.p() as *const ValueType).offset(self.val as isize) }

    #[inline]
    pub unsafe fn mem_type(self) -> MachineType { *(MEM_TYPE.p() as *const MachineType).offset(self.val as isize) }

    #[inline]
    pub unsafe fn for_value_kind(kind: ValueKind, is_signed: bool) -> Self {
        match kind {
            ValueKind::I32 => Self::new(LoadTypeValue::I32Load),
            ValueKind::I64 => Self::new(LoadTypeValue::I64Load),
            ValueKind::F32 => Self::new(LoadTypeValue::F32Load),
            ValueKind::F64 => Self::new(LoadTypeValue::F64Load),
            ValueKind::S128 => Self::new(LoadTypeValue::S128Load),
            ValueKind::I8 => Self::new(if is_signed { LoadTypeValue::I32Load8S } else { LoadTypeValue::I32Load8U }),
            ValueKind::I16 => Self::new(if is_signed { LoadTypeValue::I32Load16S } else { LoadTypeValue::I32Load16U }),
            ValueKind::F16 => Self::new(LoadTypeValue::F32LoadF16),
            ValueKind::Void | ValueKind::Ref | ValueKind::RefNull | ValueKind::Top | ValueKind::Bottom => {
                unreachable!()
            }
        }
    }
}

pub static LOAD_SIZE: rt::Const<[u8; 16]> = rt::Const::new([4, 1, 1, 2, 2, 8, 1, 1, 2, 2, 4, 4, 2, 4, 8, 16]);

pub static LOAD_SIZE_LOG2: rt::Const<[u8; 16]> = rt::Const::new([2, 0, 0, 1, 1, 3, 0, 0, 1, 1, 2, 2, 1, 2, 3, 4]);

pub static VALUE_TYPE: rt::Const<[ValueType; 16]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
]);

pub static MEM_TYPE: rt::Const<[MachineType; 16]> = rt::Const::new([
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word8, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word8, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Word16, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word16, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 },
    MachineType { representation: MachineRepresentation::Word8, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word8, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Word16, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word16, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Float16, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Float32, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Float64, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Simd128, semantic: MachineSemantic::None },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreType {
    pub val: StoreTypeValue,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StoreTypeValue {
    I32Store,
    I32Store8,
    I32Store16,
    I64Store,
    I64Store8,
    I64Store16,
    I64Store32,
    F32StoreF16,
    F32Store,
    F64Store,
    S128Store,
}

impl StoreType {
    /// Allow implicit conversion of the enum value to this wrapper.
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn new(val: StoreTypeValue) -> Self { Self { val } }

    #[inline]
    pub unsafe fn value(self) -> StoreTypeValue { self.val }

    #[inline]
    pub unsafe fn size_log_2(self) -> u32 { *(STORE_SIZE_LOG2.p() as *const u8).offset(self.val as isize) as u32 }

    #[inline]
    pub unsafe fn size(self) -> u32 { 1i32.wrapping_shl(self.size_log_2()) as u32 }

    #[inline]
    pub unsafe fn value_type(self) -> ValueType {
        *(STORE_TYPE_VALUE_TYPE.p() as *const ValueType).offset(self.val as isize)
    }

    #[inline]
    pub unsafe fn mem_rep(self) -> MachineRepresentation {
        *(MEM_REP.p() as *const MachineRepresentation).offset(self.val as isize)
    }

    #[inline]
    pub unsafe fn for_value_kind(kind: ValueKind) -> Self {
        match kind {
            ValueKind::I32 => Self::new(StoreTypeValue::I32Store),
            ValueKind::I64 => Self::new(StoreTypeValue::I64Store),
            ValueKind::F32 => Self::new(StoreTypeValue::F32Store),
            ValueKind::F64 => Self::new(StoreTypeValue::F64Store),
            ValueKind::S128 => Self::new(StoreTypeValue::S128Store),
            ValueKind::I8 => Self::new(StoreTypeValue::I32Store8),
            ValueKind::I16 => Self::new(StoreTypeValue::I32Store16),
            ValueKind::F16 => Self::new(StoreTypeValue::F32StoreF16),
            ValueKind::Void | ValueKind::Ref | ValueKind::RefNull | ValueKind::Top | ValueKind::Bottom => {
                unreachable!()
            }
        }
    }
}

pub static STORE_SIZE_LOG2: rt::Const<[u8; 11]> = rt::Const::new([2, 0, 1, 3, 0, 1, 2, 1, 2, 3, 4]);

pub static STORE_TYPE_VALUE_TYPE: rt::Const<[ValueType; 11]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
]);

pub static MEM_REP: rt::Const<[MachineRepresentation; 11]> = rt::Const::new([
    MachineRepresentation::Word32,
    MachineRepresentation::Word8,
    MachineRepresentation::Word16,
    MachineRepresentation::Word64,
    MachineRepresentation::Word8,
    MachineRepresentation::Word16,
    MachineRepresentation::Word32,
    MachineRepresentation::Float16,
    MachineRepresentation::Float32,
    MachineRepresentation::Float64,
    MachineRepresentation::Simd128,
]);

const _: () = assert!(generic_kind::ANY == (generic_kind::ANY & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::ARRAY == (generic_kind::ARRAY & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::BOTTOM == (generic_kind::BOTTOM & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::CONT == (generic_kind::CONT & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::EQ == (generic_kind::EQ & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::EXN == (generic_kind::EXN & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::EXTERN == (generic_kind::EXTERN & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::EXTERN_STRING == (generic_kind::EXTERN_STRING & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::FUNC == (generic_kind::FUNC & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::NO_CONT == (generic_kind::NO_CONT & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::NO_EXN == (generic_kind::NO_EXN & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::NO_EXTERN == (generic_kind::NO_EXTERN & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::NO_FUNC == (generic_kind::NO_FUNC & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::NO_WAITQUEUE == (generic_kind::NO_WAITQUEUE & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::NONE == (generic_kind::NONE & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::STRING == (generic_kind::STRING & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::STRING_VIEW_ITER == (generic_kind::STRING_VIEW_ITER & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::STRING_VIEW_WTF16 == (generic_kind::STRING_VIEW_WTF16 & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::STRING_VIEW_WTF8 == (generic_kind::STRING_VIEW_WTF8 & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::STRUCT == (generic_kind::STRUCT & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::TOP == (generic_kind::TOP & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::VOID == (generic_kind::VOID & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::WAITQUEUE == (generic_kind::WAITQUEUE & GENERIC_KIND_MASK));

const _: () = assert!(generic_kind::I31 == (generic_kind::I31 & (GENERIC_KIND_MASK | BitFieldBool4U32::MASK_BOOL)));

const _: () = assert!(numeric_kind::F16 == (numeric_kind::F16 & NUMERIC_KIND_MASK));

const _: () = assert!(numeric_kind::F32 == (numeric_kind::F32 & NUMERIC_KIND_MASK));

const _: () = assert!(numeric_kind::F64 == (numeric_kind::F64 & NUMERIC_KIND_MASK));

const _: () = assert!(numeric_kind::I16 == (numeric_kind::I16 & NUMERIC_KIND_MASK));

const _: () = assert!(numeric_kind::I32 == (numeric_kind::I32 & NUMERIC_KIND_MASK));

const _: () = assert!(numeric_kind::I64 == (numeric_kind::I64 & NUMERIC_KIND_MASK));

const _: () = assert!(numeric_kind::I8 == (numeric_kind::I8 & NUMERIC_KIND_MASK));

const _: () = assert!(numeric_kind::S128 == (numeric_kind::S128 & NUMERIC_KIND_MASK));

impl ValueTypeBase {
    pub unsafe fn value_type_code_numeric(this: *const Self) -> ValueTypeCode {
        match (*this).numeric_kind() {
            numeric_kind::I32 => return I32_CODE,
            numeric_kind::I64 => return I64_CODE,
            numeric_kind::F32 => return F32_CODE,
            numeric_kind::F64 => return F64_CODE,
            numeric_kind::S128 => return S128_CODE,
            numeric_kind::I8 => return I8_CODE,
            numeric_kind::I16 => return I16_CODE,
            numeric_kind::F16 => return F16_CODE,
            _ => {}
        }
        unreachable!()
    }

    pub unsafe fn value_type_code_generic(this: *const Self) -> ValueTypeCode {
        match (*this).generic_kind() {
            generic_kind::NO_CONT => return NO_CONT_CODE,
            generic_kind::NO_EXN => return NO_EXN_CODE,
            generic_kind::NO_EXTERN => return NO_EXTERN_CODE,
            generic_kind::NO_FUNC => return NO_FUNC_CODE,
            generic_kind::NO_WAITQUEUE => return NO_WAITQUEUE_CODE,
            generic_kind::NONE => return NONE_CODE,
            generic_kind::FUNC => return FUNC_REF_CODE,
            generic_kind::ANY => return ANY_REF_CODE,
            generic_kind::EXTERN => return EXTERN_REF_CODE,
            generic_kind::EXN => return EXN_REF_CODE,
            generic_kind::CONT => return CONT_REF_CODE,
            generic_kind::WAITQUEUE => return WAITQUEUE_REF_CODE,
            generic_kind::EQ => return EQ_REF_CODE,
            generic_kind::STRUCT => return STRUCT_REF_CODE,
            generic_kind::ARRAY => return ARRAY_REF_CODE,
            generic_kind::STRING => return STRING_REF_CODE,
            generic_kind::STRING_VIEW_WTF8 => return STRING_VIEW_WTF8_CODE,
            generic_kind::STRING_VIEW_WTF16 => return STRING_VIEW_WTF16_CODE,
            generic_kind::STRING_VIEW_ITER => return STRING_VIEW_ITER_CODE,
            generic_kind::I31 => return I31_REF_CODE,
            generic_kind::VOID => return VOID_CODE,
            generic_kind::TOP => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            generic_kind::BOTTOM => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            generic_kind::EXTERN_STRING => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
            _ => {}
        }
        unreachable!()
    }

    pub unsafe fn generic_heaptype_name(ret: *mut basic_string<i8>, this: *const Self) {
        rt::object!(buf = basic_ostringstream::construct());
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&(*this).is_shared()) {
            print_str(buf as *mut basic_ostream, c"shared ".as_ptr());
        }
        match (*this).generic_kind() {
            generic_kind::VOID => {
                print_str(buf as *mut basic_ostream, c"<void>".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::TOP => {
                print_str(buf as *mut basic_ostream, c"<top>".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::BOTTOM => {
                print_str(buf as *mut basic_ostream, c"<bot>".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::EXTERN_STRING => {
                print_str(buf as *mut basic_ostream, c"<extern_string>".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::NO_CONT => {
                print_str(buf as *mut basic_ostream, c"nocont".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::NO_EXN => {
                print_str(buf as *mut basic_ostream, c"noexn".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::NO_EXTERN => {
                print_str(buf as *mut basic_ostream, c"noextern".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::NO_FUNC => {
                print_str(buf as *mut basic_ostream, c"nofunc".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::NO_WAITQUEUE => {
                print_str(buf as *mut basic_ostream, c"nowaitqueue".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::NONE => {
                print_str(buf as *mut basic_ostream, c"none".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::FUNC => {
                print_str(buf as *mut basic_ostream, c"func".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::ANY => {
                print_str(buf as *mut basic_ostream, c"any".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::EXTERN => {
                print_str(buf as *mut basic_ostream, c"extern".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::EXN => {
                print_str(buf as *mut basic_ostream, c"exn".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::CONT => {
                print_str(buf as *mut basic_ostream, c"cont".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::WAITQUEUE => {
                print_str(buf as *mut basic_ostream, c"waitqueue".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::EQ => {
                print_str(buf as *mut basic_ostream, c"eq".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::STRUCT => {
                print_str(buf as *mut basic_ostream, c"struct".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::ARRAY => {
                print_str(buf as *mut basic_ostream, c"array".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::STRING => {
                print_str(buf as *mut basic_ostream, c"string".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::STRING_VIEW_WTF8 => {
                print_str(buf as *mut basic_ostream, c"stringview_wtf8".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::STRING_VIEW_WTF16 => {
                print_str(buf as *mut basic_ostream, c"stringview_wtf16".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::STRING_VIEW_ITER => {
                print_str(buf as *mut basic_ostream, c"stringview_iter".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            generic_kind::I31 => {
                print_str(buf as *mut basic_ostream, c"i31".as_ptr());
                basic_ostringstream::str(ret, buf);
                return;
            }
            _ => {}
        }
        unreachable!()
    }

    pub unsafe fn name(ret: *mut basic_string<i8>, this: *const Self) {
        if (*this).is_numeric() {
            match (*this).numeric_kind() {
                numeric_kind::I32 => {
                    <basic_string<i8>>::construct_with_s(ret, c"i32".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                numeric_kind::I64 => {
                    <basic_string<i8>>::construct_with_s(ret, c"i64".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                numeric_kind::F32 => {
                    <basic_string<i8>>::construct_with_s(ret, c"f32".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                numeric_kind::F64 => {
                    <basic_string<i8>>::construct_with_s(ret, c"f64".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                numeric_kind::S128 => {
                    <basic_string<i8>>::construct_with_s(ret, c"v128".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                numeric_kind::I8 => {
                    <basic_string<i8>>::construct_with_s(ret, c"i8".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                numeric_kind::I16 => {
                    <basic_string<i8>>::construct_with_s(ret, c"i16".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                numeric_kind::F16 => {
                    <basic_string<i8>>::construct_with_s(ret, c"f16".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                _ => {}
            }
            unreachable!();
        }
        rt::object!(buf = basic_ostringstream::construct());
        if (*this).has_index() {
            print_str(buf as *mut basic_ostream, c"(ref ".as_ptr());
            if (*this).is_nullable() {
                print_str(buf as *mut basic_ostream, c"null ".as_ptr());
            }
            if (*this).is_exact() {
                print_str(buf as *mut basic_ostream, c"exact ".as_ptr());
            }
            print_str(basic_ostream::shl_u32(buf as *mut basic_ostream, (*this).raw_index().index), c")".as_ptr());
            if (*this).can_be_i31() {
                print_str(buf as *mut basic_ostream, c"|i31".as_ptr());
            }
        } else {
            let kind = (*this).generic_kind();
            if (*this).is_nullable() {
                if kind == generic_kind::NONE {
                    // The code below would produce "noneref", and we need to keep it
                    // that way for "(ref none)", so we need this special case.
                    <basic_string<i8>>::construct_with_s(
                        ret,
                        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&(*this).is_shared()) {
                            c"(shared nullref)".as_ptr()
                        } else {
                            c"nullref".as_ptr()
                        },
                        rt::zeroed!(allocator<i8>),
                    );
                    return;
                } else if kind == generic_kind::NO_EXN {
                    <basic_string<i8>>::construct_with_s(
                        ret,
                        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&(*this).is_shared()) {
                            c"(shared nullexnref)".as_ptr()
                        } else {
                            c"nullexnref".as_ptr()
                        },
                        rt::zeroed!(allocator<i8>),
                    );
                    return;
                } else if kind == generic_kind::NO_EXTERN {
                    <basic_string<i8>>::construct_with_s(
                        ret,
                        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&(*this).is_shared()) {
                            c"(shared nullexternref)".as_ptr()
                        } else {
                            c"nullexternref".as_ptr()
                        },
                        rt::zeroed!(allocator<i8>),
                    );
                    return;
                } else if kind == generic_kind::NO_FUNC {
                    <basic_string<i8>>::construct_with_s(
                        ret,
                        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&(*this).is_shared()) {
                            c"(shared nullfuncref)".as_ptr()
                        } else {
                            c"nullfuncref".as_ptr()
                        },
                        rt::zeroed!(allocator<i8>),
                    );
                    return;
                } else if kind == generic_kind::NO_CONT {
                    <basic_string<i8>>::construct_with_s(
                        ret,
                        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&(*this).is_shared()) {
                            c"(shared nullcontref)".as_ptr()
                        } else {
                            c"nullcontref".as_ptr()
                        },
                        rt::zeroed!(allocator<i8>),
                    );
                    return;
                }
            }
            let shorthand =
                ((*this).is_nullable() || (*this).is_sentinel() || (*this).is_string_view()) && !(*this).is_exact();
            let append_ref = (*this).is_nullable() && !(*this).is_sentinel() && !(*this).is_exact();
            if !shorthand {
                print_str(buf as *mut basic_ostream, c"(ref ".as_ptr());
            }
            if !shorthand && (*this).is_nullable() {
                print_str(buf as *mut basic_ostream, c"null ".as_ptr());
            }
            {
                rt::temp!(t, basic_string<i8>);
                Self::generic_heaptype_name(t.p(), this);
                print_string(buf as *mut basic_ostream, t.live());
            }
            if append_ref {
                print_str(buf as *mut basic_ostream, c"ref".as_ptr());
            }
            if !shorthand {
                print_str(buf as *mut basic_ostream, c")".as_ptr());
            }
            let default_can_be_i31 = kind == generic_kind::I31 || kind == generic_kind::EQ || kind == generic_kind::ANY;
            if (*this).can_be_i31() != default_can_be_i31 {
                print_str(
                    buf as *mut basic_ostream,
                    if (*this).can_be_i31() { c"|i31".as_ptr() } else { c"∖i31".as_ptr() },
                );
            }
        }
        basic_ostringstream::str(ret, buf);
    }
}

pub unsafe fn wasm_return_type_from_signature(wasm_signature: *const CanonicalSig) -> optional<ValueKind> {
    if Signature::<CanonicalValueType>::return_count(wasm_signature as *const Signature<CanonicalValueType>) == 0 {
        return optional::<ValueKind>::new_value_kind();
    }
    let return_type =
        Signature::<CanonicalValueType>::get_return(wasm_signature as *const Signature<CanonicalValueType>, 0);
    optional::from_v(return_type.base.kind())
}

pub unsafe fn equivalent_numeric_sig(a: *const CanonicalSig, b: *const Signature<ValueType>) -> bool {
    if Signature::<CanonicalValueType>::parameter_count(a as *const Signature<CanonicalValueType>)
        != Signature::<ValueType>::parameter_count(b)
    {
        return false;
    }
    if Signature::<CanonicalValueType>::return_count(a as *const Signature<CanonicalValueType>)
        != Signature::<ValueType>::return_count(b)
    {
        return false;
    }
    let a_types = Signature::<CanonicalValueType>::all(a as *const Signature<CanonicalValueType>);
    let b_types = Signature::<ValueType>::all(b);
    for i in 0..a_types.size() {
        if !(*a_types.index(i)).base.is_numeric() {
            return false;
        }
        if (*a_types.index(i)).base.kind() != (*b_types.index(i)).base.kind() {
            return false;
        }
    }
    true
}

pub unsafe fn replace_type_in_sig(
    zone: *mut Zone,
    sig: *const Signature<ValueType>,
    from: ValueType,
    to: ValueType,
    num_replacements: usize,
) -> *const Signature<ValueType> {
    let param_occurences = count::<*const ValueType, *const ValueType>(
        Signature::<ValueType>::parameters(sig).begin(),
        Signature::<ValueType>::parameters(sig).end(),
        &raw const from,
    ) as usize;
    let return_occurences = count::<*const ValueType, *const ValueType>(
        Signature::<ValueType>::returns(sig).begin(),
        Signature::<ValueType>::returns(sig).end(),
        &raw const from,
    ) as usize;
    if param_occurences == 0 && return_occurences == 0 {
        return sig;
    }
    let mut builder = SignatureBuilderFunctionSig::new(
        zone,
        Signature::<ValueType>::return_count(sig)
            .wrapping_add(return_occurences.wrapping_mul(num_replacements.wrapping_sub(1))),
        Signature::<ValueType>::parameter_count(sig)
            .wrapping_add(param_occurences.wrapping_mul(num_replacements.wrapping_sub(1))),
    );
    let range = Signature::<ValueType>::returns(sig);
    for ret_ in rt::values(range.begin(), range.end()) {
        if ret_.eq(from) {
            for _ in 0..num_replacements {
                SignatureBuilderFunctionSig::add_return(&raw mut builder, to);
            }
        } else {
            SignatureBuilderFunctionSig::add_return(&raw mut builder, ret_);
        }
    }
    let range_2 = Signature::<ValueType>::parameters(sig);
    for param in rt::values(range_2.begin(), range_2.end()) {
        if param.eq(from) {
            for _ in 0..num_replacements {
                SignatureBuilderFunctionSig::add_param(&raw mut builder, to);
            }
        } else {
            SignatureBuilderFunctionSig::add_param(&raw mut builder, param);
        }
    }
    SignatureBuilderFunctionSig::get(&raw const builder)
}

pub unsafe fn get_i32_sig(zone: *mut Zone, sig: *const Signature<ValueType>) -> *const Signature<ValueType> {
    replace_type_in_sig(zone, sig, WASM_I64.to_value_type(), WASM_I32.to_value_type(), 2)
}

impl CanonicalSig {
    /// For predefined signatures, where we know what we're doing.
    pub unsafe fn construct(
        this: *mut Self,
        return_count: usize,
        parameter_count: usize,
        reps: *const CanonicalValueType,
        index: CanonicalTypeIndex,
    ) {
        *(this as *mut Signature<CanonicalValueType>) =
            Signature::<CanonicalValueType>::new(return_count, parameter_count, reps);
        (*this).signature_hash = SignatureHasher::hash::<Self>(this);
        (*this).index = index;
    }
}

impl CanonicalSigBuilder {
    pub unsafe fn get(this: *const Self, index: CanonicalTypeIndex) -> *const CanonicalSig {
        let sig = SignatureBuilder::<CanonicalSig, CanonicalValueType>::get(
            this as *const SignatureBuilder<CanonicalSig, CanonicalValueType>,
        );
        (*sig).signature_hash = SignatureHasher::hash::<CanonicalSig>(sig);
        (*sig).index = index;
        sig
    }
}
