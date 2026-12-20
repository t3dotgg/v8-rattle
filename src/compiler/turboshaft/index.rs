// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/index.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::hashing::hash_value_u32;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::compiler::turboshaft::operations::op_shl_OpIndex;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MaybeRegisterRepresentation, RegisterRepresentation, WordRepresentation,
    maybe_register_representation_enum,
};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray};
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
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::objects::union::{JSPrimitive, Union_Smi_HeapNumber_Undefined, Union_WasmStruct_01ff, internal_Union_e13b5};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmFuncRef, WasmImportData, WasmNull, WasmStruct, WasmTrustedInstanceData,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase_MixingHashState, MixingHashState};

/// Operations occupy at least 2 slots, therefore we assign one id per two slots.
pub const kSlotsPerId: usize = 2;

/// `OpIndex` is an offset from the beginning of the operations buffer.
/// Compared to `Operation*`, it is more memory efficient (32bit) and stable when
/// the operations buffer is re-allocated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpIndex {
    /// In DEBUG builds, the offset's second lowest bit contains the graph
    /// generation % 2, so one should keep this in mind when looking at the value
    /// of the offset.
    pub offset_: u32,
}

impl OpIndex {
    /// We make this constructor protected so that integers are not easily
    /// convertible to OpIndex. FromOffset should be used instead to create an
    /// OpIndex from an offset.
    #[inline]
    pub unsafe fn new_u32(offset: u32) -> Self { Self { offset_: offset } }

    #[inline]
    pub unsafe fn FromOffset(offset: u32, generation_bit: u32) -> Self { Self::new_u32(offset) }

    #[inline]
    pub unsafe fn new() -> Self { Self { offset_: u32::MAX } }

    #[inline]
    pub unsafe fn id(self) -> u32 {
        // Operations are stored at an offset that's a multiple of
        // `sizeof(OperationStorageSlot)`. In addition, an operation occupies at
        // least `kSlotsPerId` many `OperationSlot`s. Therefore, we can assign id's
        // by dividing by `kSlotsPerId`. A compact id space is important, because it
        // makes side-tables smaller.
        (self.offset_ as usize / size_of::<usize>() / kSlotsPerId) as u32
    }

    #[inline]
    pub unsafe fn hash(self) -> u32 {
        // It can be useful to hash OpIndex::Invalid(), so we have this `hash`
        // function, which returns the id, but without DCHECKing that Invalid is
        // valid.
        (self.offset_ as usize / size_of::<usize>() / kSlotsPerId) as u32
    }

    #[inline]
    pub unsafe fn offset(self) -> u32 { self.offset_ }

    #[inline]
    pub unsafe fn valid(self) -> bool { self.op_ne(Self::Invalid()) }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new() }

    /// Encode an external node id (e.g. Turbofan or Maglev) in the `OpIndex` type.
    /// Only used for node origins that point to nodes in a different graph.
    #[inline]
    pub unsafe fn EncodeExternalId(id: u32) -> Self {
        let mut result = Self::new_u32(id.wrapping_mul(size_of::<usize>() as u32));
        result.offset_ = result.offset_.wrapping_add(Self::kExternalIdFlag);
        result
    }

    #[inline]
    pub unsafe fn DecodeExternalId(self) -> u32 { (self.offset_ as usize / size_of::<usize>()) as u32 }

    #[inline]
    pub unsafe fn IsExternalId(self) -> bool {
        self.offset_ as usize % size_of::<usize>() == Self::kExternalIdFlag as usize
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.offset_ == other.offset_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.offset_ != other.offset_ }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.offset_ < other.offset_ }

    #[inline]
    pub unsafe fn op_gt(self, other: Self) -> bool { self.offset_ > other.offset_ }

    #[inline]
    pub unsafe fn op_le(self, other: Self) -> bool { self.offset_ <= other.offset_ }

    pub const kExternalIdFlag: u32 = 1;
}

#[inline]
pub unsafe fn AbslHashValue_MixingHashState(h: MixingHashState, idx: *const OpIndex) -> MixingHashState {
    HashStateBase_MixingHashState::hash_internal_combine_MixingHashState_T_1676_a7deb::<u32>(
        h,
        &raw const (*idx).offset_,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalOpIndex {
    pub base: OpIndex,
}

impl OptionalOpIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }

    #[inline]
    pub unsafe fn new_OpIndex(other: OpIndex) -> Self { Self { base: other } }

    #[inline]
    pub unsafe fn Nullopt() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }

    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.valid() }

    #[inline]
    pub unsafe fn value(self) -> OpIndex { self.base }

    #[inline]
    pub unsafe fn value_or_invalid(self) -> OpIndex { self.base }
}

#[inline]
pub unsafe fn AbslHashValue_MixingHashState_OptionalOpIndex_ref(
    h: MixingHashState,
    idx: *const OptionalOpIndex,
) -> MixingHashState {
    HashStateBase_MixingHashState::hash_internal_combine_MixingHashState_T_1676_a7deb::<u32>(
        h,
        &raw const (*idx).base.offset_,
    )
}

#[inline(always)]
pub unsafe fn op_shl(os: *mut ostream, idx: OptionalOpIndex) -> *mut ostream {
    op_shl_OpIndex(os, idx.value_or_invalid())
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
pub struct WordWithBits<const Bits: usize> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatWithBits<const Bits: usize> {
    pub _empty: u8,
}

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

pub type Float = UntaggedUnion<FloatWithBits<32>, FloatWithBits<64>>;

pub type Word = UntaggedUnion<WordWithBits<32>, WordWithBits<64>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallTarget {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tuple_Object_Word64_Word32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tuple<Ts0, Ts1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Ts0, Ts1)>,
}

pub type Tuple_Word_Word32 = Tuple<Word, WordWithBits<32>>;

pub type Tuple_Word32_Any = Tuple<WordWithBits<32>, Any>;

pub type Word32Pair = Tuple<WordWithBits<32>, WordWithBits<32>>;

pub type Tuple_Word64_Word32 = Tuple<WordWithBits<64>, WordWithBits<32>>;

pub type Word64Pair = Tuple<WordWithBits<64>, WordWithBits<64>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_Word32 {
    pub _empty: u8,
}

impl v_traits_Word32 {
    pub const rep: WordRepresentation = WordRepresentation {
        base: RegisterRepresentation {
            base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kWord32 },
        },
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_Word64 {
    pub _empty: u8,
}

impl v_traits_Word64 {
    pub const rep: WordRepresentation = WordRepresentation {
        base: RegisterRepresentation {
            base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kWord64 },
        },
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_Float32 {
    pub _empty: u8,
}

impl v_traits_Float32 {
    pub const rep: FloatRepresentation = FloatRepresentation {
        base: RegisterRepresentation {
            base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kFloat32 },
        },
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_Float64 {
    pub _empty: u8,
}

impl v_traits_Float64 {
    pub const rep: FloatRepresentation = FloatRepresentation {
        base: RegisterRepresentation {
            base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kFloat64 },
        },
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_Smi {
    pub _empty: u8,
}

impl v_traits_Smi {
    pub const rep: RegisterRepresentation = RegisterRepresentation {
        base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kTagged },
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_v_traits_98e65<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub const turboshaft_rep_f4c3a: RegisterRepresentation = RegisterRepresentation {
    base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kTagged },
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_v_traits_8bd53<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type v_traits_bc63 = turboshaft_v_traits_8bd53<internal_Union_e13b5<FixedArray, FixedDoubleArray>>;

pub type v_traits_Union_HeapNumber_Undefined = turboshaft_v_traits_8bd53<internal_Union_e13b5<HeapNumber, Undefined>>;

pub type v_traits_Number = turboshaft_v_traits_8bd53<internal_Union_e13b5<Smi, HeapNumber>>;

impl v_traits_bc63 {
    pub const turboshaft_rep_6ba6c: RegisterRepresentation = turboshaft_rep_f4c3a;
}

impl v_traits_Union_HeapNumber_Undefined {
    pub const turboshaft_rep_91534: RegisterRepresentation = turboshaft_rep_f4c3a;
}

pub const turboshaft_rep_7c56f: RegisterRepresentation = v_traits_Smi::rep;

/// V<> represents an SSA-value that is parameterized with the type of the value.
/// Types from the `Object` hierarchy can be provided as well as the abstract
/// representation classes (`Word32`, ...) defined above.
/// Prefer using V<> instead of a plain OpIndex where possible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V<T> {
    pub base: OpIndex,
    pub _of: std::marker::PhantomData<T>,
}

pub type V_Union_ByteArray_FixedArray = V<internal_Union_e13b5<ByteArray, FixedArray>>;

pub type V_Union_FeedbackVector_Undefined = V<internal_Union_e13b5<FeedbackVector, Undefined>>;

pub type V_4d42 = V<internal_Union_e13b5<FixedArray, FixedDoubleArray>>;

pub type V_Union_HeapNumber_Undefined = V<internal_Union_e13b5<HeapNumber, Undefined>>;

pub type V_Number = V<internal_Union_e13b5<Smi, HeapNumber>>;

pub type V_Union_String__Undefined = V<internal_Union_e13b5<String_, Undefined>>;

pub type V_Union_String__WasmNull = V<internal_Union_e13b5<String_, WasmNull>>;

pub type V_Union_WasmArray_WasmNull = V<internal_Union_e13b5<WasmArray, WasmNull>>;

pub type V_Union_WasmStruct_WasmCustomMap = V<internal_Union_e13b5<WasmStruct, WasmCustomMap>>;

pub type V_ae62 = V<internal_Union_e13b5<WasmTrustedInstanceData, WasmImportData>>;

pub type V_Tuple_Any_Any = V<Tuple<Any, Any>>;

pub type V_AnyOrNone = V<UntaggedUnion<Any, None_>>;

pub type V_AnyFrameState = V<UntaggedUnion<EagerFrameState, LazyFrameState>>;

pub type V_Untagged = V<UntaggedUnion<Word, Float>>;

impl V<BigInt> {
    pub const turboshaft_rep_00ad7: RegisterRepresentation = turboshaft_rep_f4c3a;
}

impl V<Boolean> {
    pub const turboshaft_rep_da3e7: RegisterRepresentation = turboshaft_rep_f4c3a;
}

impl V<HeapObject> {
    pub const turboshaft_rep_fe494: RegisterRepresentation = turboshaft_rep_f4c3a;
}

pub static V_HeapObject_rep_: rt::Const<RegisterRepresentation> = rt::Const::new(V::<HeapObject>::turboshaft_rep_fe494);

impl V<InternalizedString> {
    pub const turboshaft_rep_76232: RegisterRepresentation = turboshaft_rep_f4c3a;
}

impl V<Map> {
    pub const turboshaft_rep_adbfe: RegisterRepresentation = turboshaft_rep_f4c3a;
}

pub static V_Map_rep_: rt::Const<RegisterRepresentation> = rt::Const::new(V::<Map>::turboshaft_rep_adbfe);

impl V<Object> {
    pub const turboshaft_rep_93145: RegisterRepresentation = turboshaft_rep_f4c3a;
}

pub static V_Object_rep_: rt::Const<RegisterRepresentation> = rt::Const::new(V::<Object>::turboshaft_rep_93145);

impl V<Smi> {
    pub const turboshaft_rep_a176c: RegisterRepresentation = v_traits_Smi::rep;
}

impl V<String_> {
    pub const turboshaft_rep_97910: RegisterRepresentation = turboshaft_rep_f4c3a;
}

pub static V_String__rep_: rt::Const<RegisterRepresentation> = rt::Const::new(V::<String_>::turboshaft_rep_97910);

impl V_4d42 {
    pub const turboshaft_rep_55d1c: RegisterRepresentation = v_traits_bc63::turboshaft_rep_6ba6c;
}

impl V_Union_HeapNumber_Undefined {
    pub const turboshaft_rep_baec8: RegisterRepresentation = v_traits_Union_HeapNumber_Undefined::turboshaft_rep_91534;
}

impl V<Union_Smi_HeapNumber_Undefined> {
    pub const turboshaft_rep_afc3d: RegisterRepresentation = turboshaft_rep_7c56f;
}

impl V_Number {
    pub const turboshaft_rep_1098e: RegisterRepresentation = turboshaft_rep_7c56f;
}

pub static V_Number_rep_: rt::Const<RegisterRepresentation> = rt::Const::new(V_Number::turboshaft_rep_1098e);

impl V<WasmFuncRef> {
    pub const turboshaft_rep_89196: RegisterRepresentation = turboshaft_rep_f4c3a;
}

impl V<FloatWithBits<32>> {
    pub const turboshaft_rep_b48b5: FloatRepresentation = v_traits_Float32::rep;
}

pub static V_Float32_rep_: rt::Const<FloatRepresentation> =
    rt::Const::new(V::<FloatWithBits<32>>::turboshaft_rep_b48b5);

impl V<FloatWithBits<64>> {
    pub const turboshaft_rep_81058: FloatRepresentation = v_traits_Float64::rep;
}

pub static V_Float64_rep_: rt::Const<FloatRepresentation> =
    rt::Const::new(V::<FloatWithBits<64>>::turboshaft_rep_81058);

impl V<WordWithBits<32>> {
    pub const turboshaft_rep_cb902: WordRepresentation = v_traits_Word32::rep;
}

pub static V_Word32_rep_: rt::Const<WordRepresentation> = rt::Const::new(V::<WordWithBits<32>>::turboshaft_rep_cb902);

impl V<WordWithBits<64>> {
    pub const turboshaft_rep_5a7ad: WordRepresentation = v_traits_Word64::rep;
}

pub static V_Word64_rep_: rt::Const<WordRepresentation> = rt::Const::new(V::<WordWithBits<64>>::turboshaft_rep_5a7ad);

impl<T: Copy> V<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new(), _of: std::marker::PhantomData } }

    /// V<T> is implicitly constructible from V<U> iff
    /// `v_traits<T>::implicitly_constructible_from<U>::value`. This is typically
    /// the case if T == U or T is a subclass of U. Different types may specify
    /// different conversion rules in the corresponding `v_traits` when necessary.
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new_T<U: Copy>(index: V<U>) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }

    #[inline]
    pub unsafe fn Cast_T<U: Copy>(index: V<U>) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }

    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }

    /// The difference between Cast and CastIfNeeded is that Cast disallows
    /// upcasting to avoid redundant Casts, whereas CastIfNeeded doesn't. In the
    /// vast majority of cases, Cast should be preferred. However, in a few cases,
    /// typically within templated functions, upcasting can be necessary, in which
    /// case CastIfNeeded can be used.
    #[inline]
    pub unsafe fn CastIfNeeded<U: Copy>(index: V<U>) -> Self { Self::new_OpIndex(index.base) }

    /// V<T> is implicitly constructible from plain OpIndex.
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index, _of: std::marker::PhantomData } }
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
    pub unsafe fn new_T<U: Copy>(index: V<U>) -> Self {
        Self { base: OptionalOpIndex::new_OpIndex(index.base), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Nullopt() -> Self { Self::new_OptionalOpIndex(OptionalOpIndex::Nullopt()) }

    #[inline]
    pub unsafe fn value(self) -> V<T> { V::<T>::Cast(self.base.value()) }

    #[inline]
    pub unsafe fn value_or_invalid(self) -> V<T> { V::<T>::Cast(self.base.value_or_invalid()) }

    /// OptionalV<T> is implicitly constructible from plain OptionalOpIndex.
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self {
        Self { base: OptionalOpIndex::new_OpIndex(index), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_OptionalOpIndex(index: OptionalOpIndex) -> Self {
        Self { base: index, _of: std::marker::PhantomData }
    }
}

/// ConstOrV<> is a generalization of V<> that allows constexpr values
/// (constants) to be passed implicitly. This allows reducers to write things
/// like
///
/// __ Word32Add(value, 1)
///
/// instead of having to write
///
/// __ Word32Add(value, __ Word32Constant(1))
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
    pub constant_value_: __Cr_optional_15d95<C>,
    pub value_: V<T>,
    pub _of: std::marker::PhantomData<T>,
}

pub type ConstOrV_Float32_f32 = ConstOrV<FloatWithBits<32>, f32>;

pub type ConstOrV_Float64_f64 = ConstOrV<FloatWithBits<64>, f64>;

pub type ConstOrV_Word32_u32 = ConstOrV<WordWithBits<32>, u32>;

pub type ConstOrV_Word64_usize = ConstOrV<WordWithBits<64>, usize>;

impl<T: Copy, C: Copy> ConstOrV<T, C> {
    #[inline]
    pub unsafe fn new(value: C) -> Self {
        Self {
            constant_value_: __Cr_optional_15d95::<C>::__Cr_new_T_389_124fd(value),
            value_: V::<T>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_is_constant_const_b83e7(this: *const Self) -> bool {
        (*this).constant_value_.base.base.base.base.base.__Cr_has_value_const_bef97()
    }

    #[inline]
    pub unsafe fn turboshaft_is_constant_const_fd403(self) -> bool {
        self.constant_value_.base.base.base.base.base.__Cr_has_value_const_bef97()
    }

    #[inline]
    pub unsafe fn constant_value(this: *const Self) -> C {
        *__Cr_optional_15d95::<C>::__Cr_op_deref_const_d5249(&raw const (*this).constant_value_)
    }

    #[inline]
    pub unsafe fn turboshaft_value_const_1cb81(this: *const Self) -> V<T> { (*this).value_ }

    #[inline]
    pub unsafe fn turboshaft_value_const_2a0a9(self) -> V<T> { self.value_ }
}

impl ConstOrV<Smi, Tagged_Smi> {
    /// ConstOrV<T> is implicitly constructible from V<U> iff V<T> is
    /// constructible from V<U>.
    #[inline]
    pub unsafe fn new_Smi(index: V<Smi>) -> Self {
        Self {
            constant_value_: __Cr_optional_15d95::<Tagged_Smi>::__Cr_new_nullopt_t_7c9c5(nullopt),
            value_: index,
            _of: std::marker::PhantomData,
        }
    }
}

impl ConstOrV_Float32_f32 {
    #[inline]
    pub unsafe fn new_Float32(index: V<FloatWithBits<32>>) -> Self {
        Self {
            constant_value_: __Cr_optional_15d95::<f32>::__Cr_new_nullopt_t_29bda(nullopt),
            value_: index,
            _of: std::marker::PhantomData,
        }
    }

    /// ConstOrV<T> is implicitly constructible from plain OpIndex.
    #[inline]
    pub unsafe fn turboshaft_new_OpIndex_OpIndex_887_25cfa(index: OpIndex) -> Self {
        Self {
            constant_value_: __Cr_optional_15d95::<f32>::__Cr_new_53b3e(),
            value_: V::<FloatWithBits<32>>::new_OpIndex(index),
            _of: std::marker::PhantomData,
        }
    }
}

impl ConstOrV_Float64_f64 {
    #[inline]
    pub unsafe fn new_Float64(index: V<FloatWithBits<64>>) -> Self {
        Self {
            constant_value_: __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt),
            value_: index,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_new_OpIndex_OpIndex_887_97efc(index: OpIndex) -> Self {
        Self {
            constant_value_: __Cr_optional_15d95::<f64>::__Cr_new_b53cd(),
            value_: V::<FloatWithBits<64>>::new_OpIndex(index),
            _of: std::marker::PhantomData,
        }
    }
}

impl ConstOrV_Word32_u32 {
    #[inline]
    pub unsafe fn new_Word32(index: V<WordWithBits<32>>) -> Self {
        Self {
            constant_value_: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
            value_: index,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_new_OpIndex_OpIndex_887_38752(index: OpIndex) -> Self {
        Self {
            constant_value_: __Cr_optional_15d95::<u32>::__Cr_new_dfa05(),
            value_: V::<WordWithBits<32>>::new_OpIndex(index),
            _of: std::marker::PhantomData,
        }
    }
}

impl ConstOrV_Word64_usize {
    #[inline]
    pub unsafe fn new_Word64(index: V<WordWithBits<64>>) -> Self {
        Self {
            constant_value_: __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt),
            value_: index,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn turboshaft_new_OpIndex_OpIndex_887_34915(index: OpIndex) -> Self {
        Self {
            constant_value_: __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
            value_: V::<WordWithBits<64>>::new_OpIndex(index),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_OpIndex {
    pub _empty: u8,
}

impl fast_hash_OpIndex {
    #[inline(always)]
    pub unsafe fn call(self, op: OpIndex) -> usize { op.hash() as usize }
}

#[inline(always)]
pub unsafe fn hash_value(op: OpIndex) -> usize { hash_value_u32(op.hash()) }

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
    pub unsafe fn to_V_BigInt_BigInt(self) -> V<BigInt> {
        // NOLINT(runtime/explicit)
        V::<BigInt>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Context_Context(self) -> V<Context> {
        // NOLINT(runtime/explicit)
        V::<Context>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_FixedArray_FixedArray(self) -> V<FixedArray> {
        // NOLINT(runtime/explicit)
        V::<FixedArray>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_HeapObject_HeapObject(self) -> V<HeapObject> {
        // NOLINT(runtime/explicit)
        V::<HeapObject>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_JSArray_JSArray(self) -> V<JSArray> {
        // NOLINT(runtime/explicit)
        V::<JSArray>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_JSFunction_JSFunction(self) -> V<JSFunction> {
        // NOLINT(runtime/explicit)
        V::<JSFunction>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_JSGlobalProxy_JSGlobalProxy(self) -> V<JSGlobalProxy> {
        // NOLINT(runtime/explicit)
        V::<JSGlobalProxy>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_JSReceiver_JSReceiver(self) -> V<JSReceiver> {
        // NOLINT(runtime/explicit)
        V::<JSReceiver>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_JSTypedArray_JSTypedArray(self) -> V<JSTypedArray> {
        // NOLINT(runtime/explicit)
        V::<JSTypedArray>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_JSWeakCollection_JSWeakCollection(self) -> V<JSWeakCollection> {
        // NOLINT(runtime/explicit)
        V::<JSWeakCollection>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Map_Map(self) -> V<Map> {
        // NOLINT(runtime/explicit)
        V::<Map>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Object_Object(self) -> V<Object> {
        // NOLINT(runtime/explicit)
        V::<Object>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Smi_Smi(self) -> V<Smi> {
        // NOLINT(runtime/explicit)
        V::<Smi>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_String__String_(self) -> V<String_> {
        // NOLINT(runtime/explicit)
        V::<String_>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_JSPrimitive_JSPrimitive(self) -> V<JSPrimitive> {
        // NOLINT(runtime/explicit)
        V::<JSPrimitive>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Union_String__Undefined_Union_String__Undefined(self) -> V_Union_String__Undefined {
        // NOLINT(runtime/explicit)
        V_Union_String__Undefined::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Union_WasmArray_WasmNull_Union_WasmArray_WasmNull(self) -> V_Union_WasmArray_WasmNull {
        // NOLINT(runtime/explicit)
        V_Union_WasmArray_WasmNull::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_bf85_d0e5(self) -> V<Union_WasmStruct_01ff> {
        // NOLINT(runtime/explicit)
        V::<Union_WasmStruct_01ff>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_WasmTrustedInstanceData_WasmTrustedInstanceData(self) -> V<WasmTrustedInstanceData> {
        // NOLINT(runtime/explicit)
        V::<WasmTrustedInstanceData>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Any_Any(self) -> V<Any> {
        // NOLINT(runtime/explicit)
        V::<Any>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_EagerFrameState_EagerFrameState(self) -> V<EagerFrameState> {
        // NOLINT(runtime/explicit)
        V::<EagerFrameState>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Float64_Float64(self) -> V<FloatWithBits<64>> {
        // NOLINT(runtime/explicit)
        V::<FloatWithBits<64>>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_LazyFrameState_LazyFrameState(self) -> V<LazyFrameState> {
        // NOLINT(runtime/explicit)
        V::<LazyFrameState>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Float_Float(self) -> V<Float> {
        // NOLINT(runtime/explicit)
        V::<Float>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Untagged_Untagged(self) -> V_Untagged {
        // NOLINT(runtime/explicit)
        V_Untagged::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Word_Word(self) -> V<Word> {
        // NOLINT(runtime/explicit)
        V::<Word>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_CallTarget_CallTarget(self) -> V<CallTarget> {
        // NOLINT(runtime/explicit)
        V::<CallTarget>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Simd128_Simd128(self) -> V<WordWithBits<128>> {
        // NOLINT(runtime/explicit)
        V::<WordWithBits<128>>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Simd256_Simd256(self) -> V<WordWithBits<256>> {
        // NOLINT(runtime/explicit)
        V::<WordWithBits<256>>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Word32_Word32(self) -> V<WordWithBits<32>> {
        // NOLINT(runtime/explicit)
        V::<WordWithBits<32>>::Cast(self.base)
    }

    #[inline]
    pub unsafe fn to_V_Word64_Word64(self) -> V<WordWithBits<64>> {
        // NOLINT(runtime/explicit)
        V::<WordWithBits<64>>::Cast(self.base)
    }
}

/// Similarly to how `ShadowyOpIndex` is a wrapper around `OpIndex` that allows
/// arbitrary conversion to `V<>`, `ShadowyOpIndexVectorWrapper` is a wrapper
/// around `base::Vector<const OpIndex>` that allows implicit conversion to
/// `base::Vector<const V<U>>` for any `U`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowyOpIndexVectorWrapper {
    pub indices_: base_Vector_d161b<OpIndex>,
}

impl ShadowyOpIndexVectorWrapper {
    #[inline]
    pub unsafe fn new_Any(indices: base_Vector_d161b<V<Any>>) -> Self {
        Self { indices_: base_Vector_d161b::<OpIndex>::new_T_usize(indices.data() as *const OpIndex, indices.size()) }
    }

    #[inline]
    pub unsafe fn new_Vector_const_OpIndex(indices: base_Vector_d161b<OpIndex>) -> Self { Self { indices_: indices } }

    #[inline]
    pub unsafe fn new(indices: base_Vector_02473<OpIndex>) -> Self {
        Self { indices_: indices.to_Vector_const_OpIndex_OpIndex() }
    }

    #[inline]
    pub unsafe fn to_Vector_const_OpIndex(self) -> base_Vector_d161b<OpIndex> {
        // NOLINT(runtime/explicit)
        self.indices_
    }

    #[inline]
    pub unsafe fn to_Vector_const_V_Any_Any(self) -> base_Vector_d161b<V<Any>> {
        // NOLINT(runtime/explicit)
        base_Vector_d161b::<V<Any>>::new_T_usize(self.indices_.data() as *const V<Any>, self.indices_.size())
    }

    #[inline]
    pub unsafe fn size(self) -> usize { self.indices_.size() }
}

/// `BlockIndex` is the index of a bound block.
/// A dominating block always has a smaller index.
/// It corresponds to the ordering of basic blocks in the operations buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockIndex {
    pub id_: u32,
}

impl BlockIndex {
    #[inline]
    pub unsafe fn new_u32(id: u32) -> Self { Self { id_: id } }

    #[inline]
    pub unsafe fn new() -> Self { Self { id_: u32::MAX } }

    #[inline]
    pub unsafe fn id(self) -> u32 { self.id_ }

    #[inline]
    pub unsafe fn valid(self) -> bool { self.op_ne(Self::Invalid()) }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new() }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.id_ == other.id_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.id_ != other.id_ }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.id_ < other.id_ }

    #[inline]
    pub unsafe fn op_gt(self, other: Self) -> bool { self.id_ > other.id_ }

    #[inline]
    pub unsafe fn op_le(self, other: Self) -> bool { self.id_ <= other.id_ }

    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.id_ >= other.id_ }
}

#[inline]
pub unsafe fn AbslHashValue_MixingHashState_BlockIndex_ref(
    h: MixingHashState,
    idx: *const BlockIndex,
) -> MixingHashState {
    HashStateBase_MixingHashState::hash_internal_combine_MixingHashState_T_1676_a7deb::<u32>(h, &raw const (*idx).id_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_BlockIndex {
    pub _empty: u8,
}

impl fast_hash_BlockIndex {
    #[inline(always)]
    pub unsafe fn call(self, op: BlockIndex) -> usize { op.id() as usize }
}

#[inline(always)]
pub unsafe fn op_ne(l: OptionalOpIndex, r: OptionalOpIndex) -> bool { l.value_or_invalid().op_ne(r.value_or_invalid()) }

#[inline(always)]
pub unsafe fn op_eq_OptionalOpIndex(l: OptionalOpIndex, r: OptionalOpIndex) -> bool {
    l.value_or_invalid().op_eq(r.value_or_invalid())
}

#[inline(always)]
pub unsafe fn op_eq(l: OptionalOpIndex, r: OpIndex) -> bool { l.value_or_invalid().op_eq(r) }
