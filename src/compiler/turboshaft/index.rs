// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/index.h

use crate::include::v8_internal::API_SYSTEM_POINTER_SIZE;
use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::ostream;
use crate::src::api::api;
use crate::src::base::hashing::{HashValueWithId, hash_value_u32};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::compiler::turboshaft::assembler::{Rep, Rep_2, Rep_3};
use crate::src::compiler::turboshaft::operations::print_op_index;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MaybeRegisterRepresentation, RegisterRepresentation, WordRepresentation,
    maybe_register_representation_enum,
};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_collection::JSWeakCollection;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalProxy, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::union::{JSPrimitive, Number, Union, Union3};
use crate::src::wasm::wasm_objects::{WasmArray, WasmCustomMap, WasmFuncRef, WasmNull, WasmStruct, WasmTrustedInstanceData};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{AbslHashValueWithIdx, HashStateBase, MixingHashState};
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::compiler::turboshaft::index::REP_STATIC;

/// Operations occupy at least 2 slots, therefore we assign one id per two slots.
pub const SLOTS_PER_ID: usize = 2;

/// `OpIndex` is an offset from the beginning of the operations buffer.
/// Compared to `Operation*`, it is more memory efficient (32bit) and stable when
/// the operations buffer is re-allocated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpIndex {
    /// In DEBUG builds, the offset's second lowest bit contains the graph
    /// generation % 2, so one should keep this in mind when looking at the value
    /// of the offset.
    pub offset: u32,
}

impl OpIndex {
    /// We make this constructor protected so that integers are not easily
    /// convertible to OpIndex. from_offset should be used instead to create an
    /// OpIndex from an offset.
    #[inline]
    pub unsafe fn with_offset(offset: u32) -> Self { Self { offset } }

    #[inline]
    pub unsafe fn from_offset(offset: u32, generation_bit: u32) -> Self { Self::with_offset(offset) }

    #[inline]
    pub unsafe fn new() -> Self { Self { offset: u32::MAX } }

    #[inline]
    pub unsafe fn id(self) -> u32 {
        // Operations are stored at an offset that's a multiple of
        // `sizeof(OperationStorageSlot)`. In addition, an operation occupies at
        // least `SLOTS_PER_ID` many `OperationSlot`s. Therefore, we can assign id's
        // by dividing by `SLOTS_PER_ID`. A compact id space is important, because it
        // makes side-tables smaller.
        (self.offset as usize / size_of::<usize>() / SLOTS_PER_ID) as u32
    }

    #[inline]
    pub unsafe fn hash(self) -> u32 {
        // It can be useful to hash OpIndex::invalid(), so we have this `hash`
        // function, which returns the id, but without DCHECKing that Invalid is
        // valid.
        (self.offset as usize / size_of::<usize>() / SLOTS_PER_ID) as u32
    }

    #[inline]
    pub unsafe fn offset(self) -> u32 { self.offset }

    #[inline]
    pub unsafe fn valid(self) -> bool { self.ne(Self::invalid()) }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::new() }

    /// Encode an external node id (e.g. Turbofan or Maglev) in the `OpIndex` type.
    /// Only used for node origins that point to nodes in a different graph.
    #[inline]
    pub unsafe fn encode_external_id(id: u32) -> Self {
        let mut result = Self::with_offset(id.wrapping_mul(size_of::<usize>() as u32));
        result.offset = result.offset.wrapping_add(Self::EXTERNAL_ID_FLAG);
        result
    }

    #[inline]
    pub unsafe fn decode_external_id(self) -> u32 { (self.offset as usize / size_of::<usize>()) as u32 }

    #[inline]
    pub unsafe fn is_external_id(self) -> bool {
        self.offset as usize % size_of::<usize>() == Self::EXTERNAL_ID_FLAG as usize
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.offset == other.offset }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.offset != other.offset }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.offset < other.offset }

    #[inline]
    pub unsafe fn gt(self, other: Self) -> bool { self.offset > other.offset }

    #[inline]
    pub unsafe fn le(self, other: Self) -> bool { self.offset <= other.offset }

    pub const EXTERNAL_ID_FLAG: u32 = 1;
}

#[inline]
pub unsafe fn absl_hash_value(h: MixingHashState, idx: *const OpIndex) -> MixingHashState {
    HashStateBase::combine_with_value::<u32>(h, &raw const (*idx).offset)
}

rt::forward!(OpIndex as New: new() -> Self = Self::new);
rt::forward!(MixingHashState as AbslHashValueWithIdx<OpIndex>: absl_hash_value(h: Self, idx: *const OpIndex) -> Self = absl_hash_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalOpIndex {
    pub base: OpIndex,
}

impl OptionalOpIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }

    #[inline]
    pub unsafe fn from_op_index(other: OpIndex) -> Self { Self { base: other } }

    #[inline]
    pub unsafe fn nullopt() -> Self { Self::from_op_index(OpIndex::invalid()) }

    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.valid() }

    #[inline]
    pub unsafe fn value(self) -> OpIndex { self.base }

    #[inline]
    pub unsafe fn value_or_invalid(self) -> OpIndex { self.base }
}

#[inline]
pub unsafe fn absl_hash_value_optional_op_index(h: MixingHashState, idx: *const OptionalOpIndex) -> MixingHashState {
    HashStateBase::combine_with_value::<u32>(h, &raw const (*idx).base.offset)
}

rt::forward!(MixingHashState as AbslHashValueWithIdx<OptionalOpIndex>: absl_hash_value(h: Self, idx: *const OptionalOpIndex) -> Self = absl_hash_value_optional_op_index);

#[inline(always)]
pub unsafe fn print_optional_op_index(os: *mut ostream, idx: OptionalOpIndex) -> *mut ostream {
    print_op_index(os, idx.value_or_invalid())
}

/// Abstract tag classes for V<>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Any {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct None_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordWithBits<const BITS: usize> {
    pub _empty: u8,
}

pub type Simd128 = WordWithBits<128>;

pub type Simd256 = WordWithBits<256>;

pub type Word32 = WordWithBits<32>;

pub type Word64 = WordWithBits<64>;

const _: () = assert!(API_SYSTEM_POINTER_SIZE as usize == size_of::<isize>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatWithBits<const BITS: usize> {
    pub _empty: u8,
}

pub type Float32 = FloatWithBits<32>;

pub type Float64 = FloatWithBits<64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EagerFrameState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyFrameState {
    pub _empty: u8,
}

/// A Union type for untagged values. For Tagged types use `Union` for now.
/// TODO(nicohartmann@): We should think about a more uniform solution some day.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntaggedUnion<Ts0, Ts1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1)>,
}

pub type AnyOrNone = UntaggedUnion<Any, None_>;

pub type AnyFrameState = UntaggedUnion<EagerFrameState, LazyFrameState>;

pub type Float = UntaggedUnion<Float32, Float64>;

pub type Untagged = UntaggedUnion<Word, Float>;

pub type Word = UntaggedUnion<Word32, Word64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallTarget {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tuple<Ts0, Ts1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1)>,
}

pub type Word32Pair = Tuple<Word32, Word32>;

pub type Word64Pair = Tuple<Word64, Word64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VTraitsWord32 {
    pub _empty: u8,
}

impl VTraitsWord32 {
    pub const REP: WordRepresentation = WordRepresentation {
        base: RegisterRepresentation {
            base: MaybeRegisterRepresentation { value: maybe_register_representation_enum::WORD32 },
        },
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VTraitsWord64 {
    pub _empty: u8,
}

impl VTraitsWord64 {
    pub const REP: WordRepresentation = WordRepresentation {
        base: RegisterRepresentation {
            base: MaybeRegisterRepresentation { value: maybe_register_representation_enum::WORD64 },
        },
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VTraitsFloat32 {
    pub _empty: u8,
}

impl VTraitsFloat32 {
    pub const REP: FloatRepresentation = FloatRepresentation {
        base: RegisterRepresentation {
            base: MaybeRegisterRepresentation { value: maybe_register_representation_enum::FLOAT32 },
        },
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VTraitsFloat64 {
    pub _empty: u8,
}

impl VTraitsFloat64 {
    pub const REP: FloatRepresentation = FloatRepresentation {
        base: RegisterRepresentation {
            base: MaybeRegisterRepresentation { value: maybe_register_representation_enum::FLOAT64 },
        },
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VTraitsSmi {
    pub _empty: u8,
}

impl VTraitsSmi {
    pub const REP: RegisterRepresentation = RegisterRepresentation {
        base: MaybeRegisterRepresentation { value: maybe_register_representation_enum::TAGGED },
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub const V_TRAITS_REP: RegisterRepresentation =
    RegisterRepresentation { base: MaybeRegisterRepresentation { value: maybe_register_representation_enum::TAGGED } };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VTraitsUnion<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl VTraitsUnion<Union<FixedArray, FixedDoubleArray>> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;
}

impl VTraitsUnion<Union<HeapNumber, Undefined>> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;
}

pub const V_TRAITS_REP_2: RegisterRepresentation = VTraitsSmi::REP;

/// V<> represents an SSA-value that is parameterized with the type of the value.
/// Types from the `Object` hierarchy can be provided as well as the abstract
/// representation classes (`word32`, ...) defined above.
/// Prefer using V<> instead of a plain OpIndex where possible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V<T> {
    pub base: OpIndex,
    pub _of: std::marker::PhantomData<T>,
}

impl V<BigInt> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;
}

impl V<Boolean> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;
}

impl V<HeapObject> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;
}

pub static REP_HEAP_OBJECT_STATIC: rt::Const<RegisterRepresentation> = rt::Const::new(V::<HeapObject>::REP);

impl V<InternalizedString> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;
}

impl V<Map> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;
}

pub static REP_MAP_STATIC: rt::Const<RegisterRepresentation> = rt::Const::new(V::<Map>::REP);

impl V<Object> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;
}

pub static REP_OBJECT_STATIC: rt::Const<RegisterRepresentation> = rt::Const::new(V::<Object>::REP);

impl V<Smi> {
    pub const REP: RegisterRepresentation = VTraitsSmi::REP;
}

impl V<String> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;
}

pub static REP_STRING_STATIC: rt::Const<RegisterRepresentation> = rt::Const::new(V::<String>::REP);

impl V<Union<FixedArray, FixedDoubleArray>> {
    pub const REP: RegisterRepresentation = VTraitsUnion::<Union<FixedArray, FixedDoubleArray>>::REP;
}

impl V<Union<HeapNumber, Undefined>> {
    pub const REP: RegisterRepresentation = VTraitsUnion::<Union<HeapNumber, Undefined>>::REP;
}

impl V<Union3<Smi, HeapNumber, Undefined>> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP_2;
}

impl V<Number> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP_2;
}

pub static REP_NUMBER_STATIC: rt::Const<RegisterRepresentation> = rt::Const::new(V::<Number>::REP);

impl V<WasmFuncRef> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;
}

impl V<Float32> {
    pub const REP: FloatRepresentation = VTraitsFloat32::REP;
}

pub static REP_FLOAT32_STATIC: rt::Const<FloatRepresentation> = rt::Const::new(V::<Float32>::REP);

impl V<Float64> {
    pub const REP: FloatRepresentation = VTraitsFloat64::REP;
}

pub static REP_FLOAT64_STATIC: rt::Const<FloatRepresentation> = rt::Const::new(V::<Float64>::REP);

impl V<Word32> {
    pub const REP: WordRepresentation = VTraitsWord32::REP;
}

pub static REP_WORD32_STATIC: rt::Const<WordRepresentation> = rt::Const::new(V::<Word32>::REP);

impl V<Word64> {
    pub const REP: WordRepresentation = VTraitsWord64::REP;
}

pub static REP_WORD64_STATIC: rt::Const<WordRepresentation> = rt::Const::new(V::<Word64>::REP);

impl<T: Copy> V<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new(), _of: std::marker::PhantomData } }

    /// V<T> is implicitly constructible from V<U> iff
    /// `v_traits<T>::implicitly_constructible_from<U>::value`. This is typically
    /// the case if T == U or T is a subclass of U. Different types may specify
    /// different conversion rules in the corresponding `v_traits` when necessary.
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_v<U: Copy>(index: V<U>) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::from_op_index(OpIndex::invalid()) }

    #[inline]
    pub unsafe fn cast<U: Copy>(index: V<U>) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::from_op_index(index.base)
    }

    #[inline]
    pub unsafe fn cast_op_index(index: OpIndex) -> Self { Self::from_op_index(index) }

    /// The difference between Cast and cast_if_needed is that Cast disallows
    /// upcasting to avoid redundant Casts, whereas cast_if_needed doesn't. In the
    /// vast majority of cases, Cast should be preferred. However, in a few cases,
    /// typically within templated functions, upcasting can be necessary, in which
    /// case cast_if_needed can be used.
    #[inline]
    pub unsafe fn cast_if_needed<U: Copy>(index: V<U>) -> Self { Self::from_op_index(index.base) }

    /// V<T> is implicitly constructible from plain OpIndex.
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_op_index(index: OpIndex) -> Self { Self { base: index, _of: std::marker::PhantomData } }
}

rt::forward!(V<HeapObject> as Rep: value() -> &'static rt::Const<RegisterRepresentation> = &REP_HEAP_OBJECT_STATIC);
rt::forward!(V<Map> as Rep: value() -> &'static rt::Const<RegisterRepresentation> = &REP_MAP_STATIC);
rt::forward!(V<Object> as Rep: value() -> &'static rt::Const<RegisterRepresentation> = &REP_OBJECT_STATIC);
#[cfg(feature = "builtins")]
rt::forward!(V<Smi> as Rep: value() -> &'static rt::Const<RegisterRepresentation> = &REP_STATIC);
rt::forward!(V<String> as Rep: value() -> &'static rt::Const<RegisterRepresentation> = &REP_STRING_STATIC);
rt::forward!(V<Number> as Rep: value() -> &'static rt::Const<RegisterRepresentation> = &REP_NUMBER_STATIC);
rt::forward!(V<Float32> as Rep_3: value() -> &'static rt::Const<FloatRepresentation> = &REP_FLOAT32_STATIC);
rt::forward!(V<Float64> as Rep_3: value() -> &'static rt::Const<FloatRepresentation> = &REP_FLOAT64_STATIC);
rt::forward!(V<Word32> as Rep_2: value() -> &'static rt::Const<WordRepresentation> = &REP_WORD32_STATIC);
rt::forward!(V<Word64> as Rep_2: value() -> &'static rt::Const<WordRepresentation> = &REP_WORD64_STATIC);

impl<T: Copy> New for V<T> {
    #[inline(always)]
    unsafe fn new() -> Self { V::<T>::new() }
}

impl<U: Copy, T: Copy> api::New<V<U>, U> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<U>) -> Self { V::<T>::from_v::<U>(index) }
}

impl<T: Copy> api::New<OpIndex, OpIndex> for V<T> {
    #[inline(always)]
    unsafe fn new(index: OpIndex) -> Self { V::<T>::from_op_index(index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalV<T> {
    pub base: OptionalOpIndex,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> OptionalV<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OptionalOpIndex::new(), _of: std::marker::PhantomData } }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_v(index: V<T>) -> Self {
        Self { base: OptionalOpIndex::from_op_index(index.base), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn nullopt() -> Self { Self::from_index(OptionalOpIndex::nullopt()) }

    #[inline]
    pub unsafe fn value(self) -> V<T> { V::<T>::cast_op_index(self.base.value()) }

    #[inline]
    pub unsafe fn value_or_invalid(self) -> V<T> { V::<T>::cast_op_index(self.base.value_or_invalid()) }

    /// OptionalV<T> is implicitly constructible from plain OptionalOpIndex.
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_index_op_index(index: OpIndex) -> Self {
        Self { base: OptionalOpIndex::from_op_index(index), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_index(index: OptionalOpIndex) -> Self { Self { base: index, _of: std::marker::PhantomData } }
}

/// ConstOrV<> is a generalization of V<> that allows constexpr values
/// (constants) to be passed implicitly. This allows reducers to write things
/// like
///
/// __ word32_add(value, 1)
///
/// instead of having to write
///
/// __ word32_add(value, __ Word32Constant(1))
///
/// which makes overall code more compact and easier to read. Functions need to
/// call `resolve` on the assembler in order to convert to V<> (which will then
/// construct the corresponding ConstantOp if the given ConstOrV<> holds a
/// constexpr value).
/// NOTICE: `ConstOrV<T>` can only be used if `v_traits<T>` provides a
/// `constexpr_type`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstOrV<T, C> {
    pub constant_value: optional<C>,
    pub value: V<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy, C: Copy> ConstOrV<T, C> {
    #[inline]
    pub unsafe fn new(value: C) -> Self {
        Self { constant_value: optional::<C>::from_v_ref(value), value: V::<T>::new(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn is_constant(this: *const Self) -> bool { (*this).constant_value.base.base.base.base.base.has_value() }

    #[inline]
    pub unsafe fn is_constant_2(self) -> bool { self.constant_value.base.base.base.base.base.has_value() }

    #[inline]
    pub unsafe fn constant_value(this: *const Self) -> C { *optional::<C>::deref(&raw const (*this).constant_value) }

    #[inline]
    pub unsafe fn value(this: *const Self) -> V<T> { (*this).value }

    #[inline]
    pub unsafe fn value_2(self) -> V<T> { self.value }
}

impl ConstOrV<Smi, TaggedSmi> {
    /// ConstOrV<T> is implicitly constructible from V<U> iff V<T> is
    /// constructible from V<U>.
    #[inline]
    pub unsafe fn from_v(index: V<Smi>) -> Self {
        Self {
            constant_value: optional::<TaggedSmi>::from_nullopt_t(NULLOPT),
            value: index,
            _of: std::marker::PhantomData,
        }
    }
}

impl ConstOrV<Float32, f32> {
    #[inline]
    pub unsafe fn from_v(index: V<Float32>) -> Self {
        Self {
            constant_value: optional::<f32>::from_nullopt_t_f32(NULLOPT),
            value: index,
            _of: std::marker::PhantomData,
        }
    }

    /// ConstOrV<T> is implicitly constructible from plain OpIndex.
    #[inline]
    pub unsafe fn from_op_index(index: OpIndex) -> Self {
        Self {
            constant_value: optional::<f32>::new_f32(),
            value: V::<Float32>::from_op_index(index),
            _of: std::marker::PhantomData,
        }
    }
}

impl ConstOrV<Float64, f64> {
    #[inline]
    pub unsafe fn from_v(index: V<Float64>) -> Self {
        Self {
            constant_value: optional::<f64>::from_nullopt_t_f64(NULLOPT),
            value: index,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_op_index(index: OpIndex) -> Self {
        Self {
            constant_value: optional::<f64>::new_f64(),
            value: V::<Float64>::from_op_index(index),
            _of: std::marker::PhantomData,
        }
    }
}

impl ConstOrV<Word32, u32> {
    #[inline]
    pub unsafe fn from_v(index: V<Word32>) -> Self {
        Self {
            constant_value: optional::<u32>::from_nullopt_t_u32(NULLOPT),
            value: index,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_op_index(index: OpIndex) -> Self {
        Self {
            constant_value: optional::<u32>::new_2(),
            value: V::<Word32>::from_op_index(index),
            _of: std::marker::PhantomData,
        }
    }
}

impl ConstOrV<Word64, usize> {
    #[inline]
    pub unsafe fn from_v(index: V<Word64>) -> Self {
        Self {
            constant_value: optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
            value: index,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_op_index(index: OpIndex) -> Self {
        Self {
            constant_value: optional::<usize>::new_2(),
            value: V::<Word64>::from_op_index(index),
            _of: std::marker::PhantomData,
        }
    }
}

impl<C: Copy, T: Copy> NewWithZone<C, (), false, (), (), false> for ConstOrV<T, C> {
    #[inline(always)]
    unsafe fn new(value: C) -> Self { ConstOrV::<T, C>::new(value) }
}

rt::forward!(ConstOrV<Smi, TaggedSmi> as api::New<V<Smi>, Smi>: new(index: V<Smi>) -> Self = ConstOrV::<Smi, TaggedSmi>::from_v);
rt::forward!(ConstOrV<Float64, f64> as api::New<V<Float64>, Float64>: new(index: V<Float64>) -> Self = ConstOrV::<Float64, f64>::from_v);
rt::forward!(ConstOrV<Word32, u32> as api::New<V<Word32>, Word32>: new(index: V<Word32>) -> Self = ConstOrV::<Word32, u32>::from_v);
rt::forward!(ConstOrV<Word64, usize> as api::New<V<Word64>, Word64>: new(index: V<Word64>) -> Self = ConstOrV::<Word64, usize>::from_v);
rt::forward!(ConstOrV<Word32, u32> as api::New<OpIndex, OpIndex>: new(index: OpIndex) -> Self = ConstOrV::<Word32, u32>::from_op_index);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashOpIndex {
    pub _empty: u8,
}

impl FastHashOpIndex {
    #[inline(always)]
    pub unsafe fn call(self, op: OpIndex) -> usize { op.hash() as usize }
}

#[inline(always)]
pub unsafe fn hash_value(op: OpIndex) -> usize { hash_value_u32(op.hash()) }

rt::forward!(OpIndex as HashValueWithId: hash_value(op: Self) -> usize = hash_value);

/// `ShadowyOpIndex` is a wrapper around `OpIndex` that allows implicit
/// conversion to arbitrary `V<>`. This is required for generic code inside the
/// `Assembler` and `CopyingPhase`. Once implicit initialization of `V<>` from
/// `OpIndex` is disabled,
///
///   OpIndex new_index = ...
///   ReduceWordUnary(new_index, ...)
///
/// will no longer compile, because `ReduceWordUnary` expects a `V<Word>` input.
/// However,
///
///   OpIndex new_index = ...
///   ReduceWordUnary(ShadowyOpIndex{new_index}, ...)
///
/// will still compile. **Do not use ShadowyOpIndex directly** in any operations
/// or reducers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowyOpIndex {
    pub base: OpIndex,
}

impl ShadowyOpIndex {
    #[inline]
    pub unsafe fn new(index: OpIndex) -> Self { Self { base: index } }

    #[inline]
    pub unsafe fn to_bigint_v(self) -> V<BigInt> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_context_v(self) -> V<Context> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_fixed_array_v(self) -> V<FixedArray> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_heap_object_v(self) -> V<HeapObject> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_js_array_v(self) -> V<JSArray> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_js_function_v(self) -> V<JSFunction> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_js_global_proxy_v(self) -> V<JSGlobalProxy> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_js_receiver_v(self) -> V<JSReceiver> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_js_typed_array_v(self) -> V<JSTypedArray> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_js_weak_collection_v(self) -> V<JSWeakCollection> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_map_v(self) -> V<Map> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_object_v(self) -> V<Object> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_smi_v(self) -> V<Smi> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_string_v(self) -> V<String> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_js_primitive_v(self) -> V<JSPrimitive> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_string_union_v(self) -> V<Union<String, Undefined>> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_wasm_array_union_v(self) -> V<Union<WasmArray, WasmNull>> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_wasm_struct_union_v(self) -> V<Union3<WasmStruct, WasmCustomMap, WasmNull>> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_wasm_trusted_instance_data_v(self) -> V<WasmTrustedInstanceData> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_any_v(self) -> V<Any> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_eager_frame_state_v(self) -> V<EagerFrameState> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_float64_v(self) -> V<Float64> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_lazy_frame_state_v(self) -> V<LazyFrameState> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_float_v(self) -> V<Float> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_untagged_v(self) -> V<Untagged> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_word_v(self) -> V<Word> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_call_target_v(self) -> V<CallTarget> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_simd128_v(self) -> V<Simd128> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_simd256_v(self) -> V<Simd256> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_word32_v(self) -> V<Word32> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_word64_v(self) -> V<Word64> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }
}

/// Similarly to how `ShadowyOpIndex` is a wrapper around `OpIndex` that allows
/// arbitrary conversion to `V<>`, `ShadowyOpIndexVectorWrapper` is a wrapper
/// around `base::Vector<const OpIndex>` that allows implicit conversion to
/// `base::Vector<const V<U>>` for any `U`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowyOpIndexVectorWrapper {
    pub indices: ConstVector<OpIndex>,
}

impl ShadowyOpIndexVectorWrapper {
    #[inline]
    pub unsafe fn new(indices: ConstVector<V<Any>>) -> Self {
        Self { indices: ConstVector::<OpIndex>::with_data(indices.data() as *const OpIndex, indices.size()) }
    }

    #[inline]
    pub unsafe fn from_op_index(indices: ConstVector<OpIndex>) -> Self { Self { indices } }

    #[inline]
    pub unsafe fn from_op_index_2(indices: Vector<OpIndex>) -> Self { Self { indices: indices.to_op_index_vector() } }

    #[inline]
    pub unsafe fn to_op_index_vector(self) -> ConstVector<OpIndex> {
        // NOLINT(runtime/explicit)
        self.indices
    }

    #[inline]
    pub unsafe fn to_any_v_vector(self) -> ConstVector<V<Any>> {
        // NOLINT(runtime/explicit)
        ConstVector::with_data(self.indices.data() as *const V<Any>, self.indices.size())
    }

    #[inline]
    pub unsafe fn size(self) -> usize { self.indices.size() }
}

/// `BlockIndex` is the index of a bound block.
/// A dominating block always has a smaller index.
/// It corresponds to the ordering of basic blocks in the operations buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockIndex {
    pub id: u32,
}

impl BlockIndex {
    #[inline]
    pub unsafe fn with_id(id: u32) -> Self { Self { id } }

    #[inline]
    pub unsafe fn new() -> Self { Self { id: u32::MAX } }

    #[inline]
    pub unsafe fn id(self) -> u32 { self.id }

    #[inline]
    pub unsafe fn valid(self) -> bool { self.ne(Self::invalid()) }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::new() }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.id == other.id }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.id != other.id }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.id < other.id }

    #[inline]
    pub unsafe fn gt(self, other: Self) -> bool { self.id > other.id }

    #[inline]
    pub unsafe fn le(self, other: Self) -> bool { self.id <= other.id }

    #[inline]
    pub unsafe fn ge(self, other: Self) -> bool { self.id >= other.id }
}

#[inline]
pub unsafe fn absl_hash_value_block_index(h: MixingHashState, idx: *const BlockIndex) -> MixingHashState {
    HashStateBase::combine_with_value::<u32>(h, &raw const (*idx).id)
}

rt::forward!(BlockIndex as New: new() -> Self = Self::new);
rt::forward!(MixingHashState as AbslHashValueWithIdx<BlockIndex>: absl_hash_value(h: Self, idx: *const BlockIndex) -> Self = absl_hash_value_block_index);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastHashBlockIndex {
    pub _empty: u8,
}

impl FastHashBlockIndex {
    #[inline(always)]
    pub unsafe fn call(self, op: BlockIndex) -> usize { op.id() as usize }
}

#[inline(always)]
pub unsafe fn ne(l: OptionalOpIndex, r: OptionalOpIndex) -> bool { l.value_or_invalid().ne(r.value_or_invalid()) }

#[inline(always)]
pub unsafe fn eq(l: OptionalOpIndex, r: OptionalOpIndex) -> bool { l.value_or_invalid().eq(r.value_or_invalid()) }

#[inline(always)]
pub unsafe fn eq_op_index(l: OptionalOpIndex, r: OpIndex) -> bool { l.value_or_invalid().eq(r) }
