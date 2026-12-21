// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/index.h

use crate::include::v8_internal::API_SYSTEM_POINTER_SIZE;
use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::optional;
use crate::lib::optional::{NULLOPT, __optional_move_assign_base, nullopt_t, optional_2, optional_3};
use crate::lib::ostream::ostream;
use crate::src::base::small_vector;
use crate::src::base::hashing::{HashValueWithId, hash_value_u32};
use crate::src::base::vector::Vector;
use crate::src::compiler::turboshaft::{assembler, turbolev_graph_builder};
use crate::src::compiler::turboshaft::assembler::{HasRep_2, NewWithIndex, Rep, Rep_2, Rep_3};
use crate::src::compiler::turboshaft::operations::print_op_index;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MaybeRegisterRepresentation, RegisterRepresentation, WordRepresentation,
    maybe_register_representation_enum,
};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextCell, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, ProtectedFixedArray, WeakFixedArray};
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray};
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{HashTableHole, TheHole};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBufferView, JSDataView, JSTypedArray};
use crate::src::objects::js_collection::JSWeakCollection;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, InternalizedString, SeqOneByteString, SeqTwoByteString, String};
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{JSAny, JSPrimitive, MaybeObject, Number, Numeric, Union, Union3, UnionBooleanSmi};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmContinuationObject, WasmCustomMap, WasmDispatchTable, WasmDispatchTableForImports, WasmExceptionTag,
    WasmFuncRef, WasmFunctionData, WasmImportData, WasmInternalFunction, WasmNull, WasmStackObject, WasmStringViewIter,
    WasmStruct, WasmTrustedInstanceData,
};
use crate::test_::unittests::compiler::turboshaft::late_load_elimination_reducer_unittest::HasRep;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{AbslHashValueWithIdx, HashStateBase, MixingHashState};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::compiler::turboshaft::index::REP_STATIC;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::bytecode_array::BytecodeArray;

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
    // DCHECK(is_external_id());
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
pub unsafe fn absl_hash_value(h: MixingHashState, idx: Ptr<OpIndex>) -> MixingHashState {
    HashStateBase::combine_with_value(h, idx.offset.p())
}

rt::forward!(OpIndex as New: new() -> Self = Self::new);
rt::forward!(MixingHashState as AbslHashValueWithIdx<OpIndex>: absl_hash_value(h: Self, idx: Ptr<OpIndex>) -> Self = absl_hash_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalOpIndex {
    pub base: OpIndex,
}

rt::derives!(OptionalOpIndex, base: OpIndex);

impl OptionalOpIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }

    #[inline]
    pub unsafe fn from_op_index(other: OpIndex) -> Self { Self { base: other } }

    #[inline]
    pub unsafe fn nullopt() -> Self { Self::from_op_index(OpIndex::invalid()) }

    #[inline]
    pub unsafe fn has_value(self) -> bool { self.valid() }

    #[inline]
    // DCHECK(has_value() || detail::generating_unreachable_operations());
    pub unsafe fn value(self) -> OpIndex { self.base }

    #[inline]
    pub unsafe fn value_or_invalid(self) -> OpIndex { self.base }
}

#[inline]
pub unsafe fn absl_hash_value_optional_op_index(h: MixingHashState, idx: Ptr<OptionalOpIndex>) -> MixingHashState {
    HashStateBase::combine_with_value(h, idx.offset.p())
}

rt::forward!(MixingHashState as AbslHashValueWithIdx<OptionalOpIndex>: absl_hash_value(h: Self, idx: Ptr<OptionalOpIndex>) -> Self = absl_hash_value_optional_op_index);

#[inline(always)]
pub unsafe fn print_optional_op_index(os: Ptr<ostream>, idx: OptionalOpIndex) -> Ptr<ostream> {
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
    pub _of: PhantomData<(Ts0, Ts1)>,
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
    pub _of: PhantomData<(Ts0, Ts1)>,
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

rt::forward!(VTraitsWord32 as HasRep: value() -> WordRepresentation = const Self::REP);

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

rt::forward!(VTraitsWord64 as HasRep: value() -> WordRepresentation = const Self::REP);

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
    pub _of: PhantomData<T>,
}

pub const V_TRAITS_REP: RegisterRepresentation =
    RegisterRepresentation { base: MaybeRegisterRepresentation { value: maybe_register_representation_enum::TAGGED } };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VTraitsUnion<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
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
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] V<T>, base: OpIndex);

impl V<BigInt> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;
}

impl V<Boolean> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;
}

impl V<HeapObject> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;

    /// V<T> is implicitly constructible from V<U> iff
    /// `v_traits<T>::implicitly_constructible_from<U>::value`. This is typically
    /// the case if T == U or T is a subclass of U. Different types may specify
    /// different conversion rules in the corresponding `v_traits` when necessary.
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_v_feedback_vector(index: V<FeedbackVector>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_string_union_heap_object(index: V<Union3<String, WasmNull, Null>>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }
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

    #[inline]
    pub unsafe fn from_v_context_cell(index: V<ContextCell>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_descriptor_array(index: V<DescriptorArray>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_function_template_info(index: V<FunctionTemplateInfo>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_array_buffer_view(index: V<JSArrayBufferView>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_data_view(index: V<JSDataView>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_js_generator_object(index: V<JSGeneratorObject>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_global_proxy(index: V<JSGlobalProxy>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_object(index: V<JSObject>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_js_primitive_wrapper(index: V<JSPrimitiveWrapper>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_receiver(index: V<JSReceiver>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_js_typed_array(index: V<JSTypedArray>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_js_weak_collection(index: V<JSWeakCollection>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_protected_fixed_array(index: V<ProtectedFixedArray>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_any(index: V<JSAny>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_smi_union(index: V<UnionBooleanSmi>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_wasm_dispatch_table(index: V<WasmDispatchTable>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_dispatch_table_for_imports(index: V<WasmDispatchTableForImports>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_function_data(index: V<WasmFunctionData>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_import_data(index: V<WasmImportData>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_internal_function(index: V<WasmInternalFunction>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_weak_fixed_array(index: V<WeakFixedArray>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }
}

pub static REP_OBJECT_STATIC: rt::Const<RegisterRepresentation> = rt::Const::new(V::<Object>::REP);

impl V<Smi> {
    pub const REP: RegisterRepresentation = VTraitsSmi::REP;
}

impl V<String> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;

    #[inline]
    pub unsafe fn from_v_seq_one_byte_string(index: V<SeqOneByteString>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_seq_two_byte_string(index: V<SeqTwoByteString>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }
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
    pub unsafe fn new() -> Self { Self { base: OpIndex::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_false(index: V<False>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_true(index: V<True>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_native_context(index: V<NativeContext>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_context(index: V<Context>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_exposed_trusted_object(index: V<ExposedTrustedObject>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_feedback_cell(index: V<FeedbackCell>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_fixed_array(index: V<FixedArray>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_heap_number(index: V<HeapNumber>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_js_array(index: V<JSArray>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_map(index: V<Map>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_null(index: V<Null>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_shared_function_info(index: V<SharedFunctionInfo>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_string(index: V<String>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_undefined(index: V<Undefined>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_wasm_array(index: V<WasmArray>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_wasm_custom_map(index: V<WasmCustomMap>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_func_ref(index: V<WasmFuncRef>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_wasm_trusted_instance_data(index: V<WasmTrustedInstanceData>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_bigint(index: V<BigInt>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_boolean(index: V<Boolean>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_cons_string(index: V<ConsString>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_heap_object(index: V<HeapObject>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_js_function(index: V<JSFunction>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_name(index: V<Name>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_property_array(index: V<PropertyArray>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_smi(index: V<Smi>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_js_primitive(index: V<JSPrimitive>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_numeric(index: V<Numeric>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_number(index: V<Number>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_string_union_string(index: V<Union<String, WasmNull>>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_array_union(index: V<Union<WasmArray, WasmNull>>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_struct_union(index: V<Union3<WasmStruct, WasmCustomMap, WasmNull>>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_exception_tag(index: V<WasmExceptionTag>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_null(index: V<WasmNull>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_wasm_stack_object(index: V<WasmStackObject>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_struct(index: V<WasmStruct>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_internalized_string(index: V<InternalizedString>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_object(index: V<Object>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_the_hole(index: V<TheHole>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_wasm_continuation_object(index: V<WasmContinuationObject>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_struct_union_2(index: V<Union<WasmStruct, WasmCustomMap>>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_float32(index: V<Float32>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_float64(index: V<Float64>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_word32_pair(index: V<Word32Pair>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_word64_tuple(index: V<Tuple<Word64, Word32>>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_float(index: V<Float>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_untagged(index: V<Untagged>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v(index: V<Word>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_simd128(index: V<Simd128>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_word32_word_with_bits(index: V<Word32>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_word64_word_with_bits(index: V<Word64>) -> Self { Self { base: index.base, _of: PhantomData } }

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
    pub unsafe fn from_op_index(index: OpIndex) -> Self { Self { base: index, _of: PhantomData } }
}

impl V<FixedArray> {
    #[inline]
    pub unsafe fn from_v_ephemeron_hash_table(index: V<EphemeronHashTable>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }
}

impl V<JSPrimitive> {
    #[inline]
    pub unsafe fn from_v_heap_number_union(index: V<Union<HeapNumber, Undefined>>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }
}

impl V<MaybeObject> {
    #[inline]
    pub unsafe fn from_v_hash_table_hole(index: V<HashTableHole>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }
}

impl V<Any> {
    #[inline]
    pub unsafe fn from_v_byte_array(index: V<ByteArray>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_fixed_array_union(index: V<Union<FixedArray, FixedDoubleArray>>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_smi_union(index: V<Union3<Smi, HeapNumber, Undefined>>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_maybe_object(index: V<MaybeObject>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_wasm_string_view_iter(index: V<WasmStringViewIter>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_object_tuple(index: V<TupleObject>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_word(index: V<Tuple<Word, Word32>>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_word32_tuple(index: V<Tuple<Word32, Any>>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_word64_pair(index: V<Word64Pair>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_any_or_none(index: V<AnyOrNone>) -> Self { Self { base: index.base, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_v_call_target(index: V<CallTarget>) -> Self { Self { base: index.base, _of: PhantomData } }
}

impl V<AnyOrNone> {
    #[inline]
    pub unsafe fn from_v_any(index: V<Any>) -> Self { Self { base: index.base, _of: PhantomData } }
}

impl V<AnyFrameState> {
    #[inline]
    pub unsafe fn from_v_eager_frame_state(index: V<EagerFrameState>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_lazy_frame_state(index: V<LazyFrameState>) -> Self {
        Self { base: index.base, _of: PhantomData }
    }
}

impl V<CallTarget> {
    #[inline]
    pub unsafe fn from_v_code(index: V<Code>) -> Self { Self { base: index.base, _of: PhantomData } }
}

rt::forward!(V<BigInt> as assembler::HasRep: value() -> RegisterRepresentation = const Self::REP);
rt::forward!(V<Boolean> as assembler::HasRep: value() -> RegisterRepresentation = const Self::REP);
#[cfg(feature = "builtins")]
rt::forward!(V<BytecodeArray> as assembler::HasRep: value() -> RegisterRepresentation = const Self::REP);
rt::forward!(V<HeapObject> as assembler::HasRep: value() -> RegisterRepresentation = const Self::REP);
rt::forward!(V<HeapObject> as Rep: value() -> &'static rt::Const<RegisterRepresentation> = &REP_HEAP_OBJECT_STATIC);
rt::forward!(V<InternalizedString> as assembler::HasRep: value() -> RegisterRepresentation = const Self::REP);
rt::forward!(V<Map> as assembler::HasRep: value() -> RegisterRepresentation = const Self::REP);
rt::forward!(V<Map> as Rep: value() -> &'static rt::Const<RegisterRepresentation> = &REP_MAP_STATIC);
rt::forward!(V<Object> as assembler::HasRep: value() -> RegisterRepresentation = const Self::REP);
rt::forward!(V<Object> as Rep: value() -> &'static rt::Const<RegisterRepresentation> = &REP_OBJECT_STATIC);
rt::forward!(V<Smi> as assembler::HasRep: value() -> RegisterRepresentation = const Self::REP);
#[cfg(feature = "builtins")]
rt::forward!(V<Smi> as Rep: value() -> &'static rt::Const<RegisterRepresentation> = &REP_STATIC);
rt::forward!(V<String> as assembler::HasRep: value() -> RegisterRepresentation = const Self::REP);
rt::forward!(V<String> as Rep: value() -> &'static rt::Const<RegisterRepresentation> = &REP_STRING_STATIC);
rt::forward!(V<Union<FixedArray, FixedDoubleArray>> as assembler::HasRep: value() -> RegisterRepresentation = const Self::REP);
rt::forward!(V<Union<HeapNumber, Undefined>> as assembler::HasRep: value() -> RegisterRepresentation = const Self::REP);
rt::forward!(V<Union3<Smi, HeapNumber, Undefined>> as assembler::HasRep: value() -> RegisterRepresentation = const Self::REP);
rt::forward!(V<Number> as assembler::HasRep: value() -> RegisterRepresentation = const Self::REP);
rt::forward!(V<Number> as Rep: value() -> &'static rt::Const<RegisterRepresentation> = &REP_NUMBER_STATIC);
rt::forward!(V<WasmFuncRef> as assembler::HasRep: value() -> RegisterRepresentation = const Self::REP);
rt::forward!(V<Float32> as Rep_3: value() -> &'static rt::Const<FloatRepresentation> = &REP_FLOAT32_STATIC);
rt::forward!(V<Float64> as Rep_3: value() -> &'static rt::Const<FloatRepresentation> = &REP_FLOAT64_STATIC);
rt::forward!(V<Word32> as HasRep_2: value() -> WordRepresentation = const Self::REP);
rt::forward!(V<Word32> as Rep_2: value() -> &'static rt::Const<WordRepresentation> = &REP_WORD32_STATIC);
rt::forward!(V<Word64> as HasRep_2: value() -> WordRepresentation = const Self::REP);
rt::forward!(V<Word64> as Rep_2: value() -> &'static rt::Const<WordRepresentation> = &REP_WORD64_STATIC);

impl<T: Copy> New for V<T> {
    #[inline(always)]
    unsafe fn new() -> Self { V::<T>::new() }
}

impl<T: Copy> small_vector::New<V<False>, False> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<False>) -> Self { V::<T>::from_v_false(index) }
}

impl<T: Copy> small_vector::New<V<True>, True> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<True>) -> Self { V::<T>::from_v_true(index) }
}

impl<T: Copy> small_vector::New<V<ExposedTrustedObject>, ExposedTrustedObject> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<ExposedTrustedObject>) -> Self { V::<T>::from_v_exposed_trusted_object(index) }
}

impl<T: Copy> small_vector::New<V<FixedArray>, FixedArray> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<FixedArray>) -> Self { V::<T>::from_v_fixed_array(index) }
}

impl<T: Copy> small_vector::New<V<HeapNumber>, HeapNumber> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<HeapNumber>) -> Self { V::<T>::from_v_heap_number(index) }
}

impl<T: Copy> small_vector::New<V<Map>, Map> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Map>) -> Self { V::<T>::from_v_map(index) }
}

impl<T: Copy> small_vector::New<V<Null>, Null> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Null>) -> Self { V::<T>::from_v_null(index) }
}

impl<T: Copy> small_vector::New<V<String>, String> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<String>) -> Self { V::<T>::from_v_string(index) }
}

impl<T: Copy> small_vector::New<V<Undefined>, Undefined> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Undefined>) -> Self { V::<T>::from_v_undefined(index) }
}

impl<T: Copy> small_vector::New<V<WasmCustomMap>, WasmCustomMap> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<WasmCustomMap>) -> Self { V::<T>::from_v_wasm_custom_map(index) }
}

impl<T: Copy> small_vector::New<V<BigInt>, BigInt> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<BigInt>) -> Self { V::<T>::from_v_bigint(index) }
}

impl<T: Copy> small_vector::New<V<Boolean>, Boolean> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Boolean>) -> Self { V::<T>::from_v_boolean(index) }
}

impl<T: Copy> small_vector::New<V<HeapObject>, HeapObject> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<HeapObject>) -> Self { V::<T>::from_v_heap_object(index) }
}

rt::forward!(V<Object> as small_vector::New<V<JSGlobalProxy>, JSGlobalProxy>: new(index: V<JSGlobalProxy>) -> Self = Self::from_v_js_global_proxy);
rt::forward!(V<Object> as small_vector::New<V<JSObject>, JSObject>: new(index: V<JSObject>) -> Self = Self::from_v_js_object);
rt::forward!(V<Object> as small_vector::New<V<JSReceiver>, JSReceiver>: new(index: V<JSReceiver>) -> Self = Self::from_v_js_receiver);

impl<T: Copy> small_vector::New<V<Smi>, Smi> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Smi>) -> Self { V::<T>::from_v_smi(index) }
}

rt::forward!(V<Object> as small_vector::New<V<JSAny>, JSAny>: new(index: V<JSAny>) -> Self = Self::from_v_js_any);

impl<T: Copy> small_vector::New<V<JSPrimitive>, JSPrimitive> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<JSPrimitive>) -> Self { V::<T>::from_v_js_primitive(index) }
}

impl<T: Copy> small_vector::New<V<Numeric>, Numeric> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Numeric>) -> Self { V::<T>::from_v_numeric(index) }
}

impl<T: Copy> small_vector::New<V<Number>, Number> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Number>) -> Self { V::<T>::from_v_number(index) }
}

impl<T: Copy> small_vector::New<V<InternalizedString>, InternalizedString> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<InternalizedString>) -> Self { V::<T>::from_v_internalized_string(index) }
}

rt::forward!(V<String> as small_vector::New<V<SeqOneByteString>, SeqOneByteString>: new(index: V<SeqOneByteString>) -> Self = Self::from_v_seq_one_byte_string);
rt::forward!(V<String> as small_vector::New<V<SeqTwoByteString>, SeqTwoByteString>: new(index: V<SeqTwoByteString>) -> Self = Self::from_v_seq_two_byte_string);

impl<T: Copy> small_vector::New<V<Object>, Object> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Object>) -> Self { V::<T>::from_v_object(index) }
}

impl<T: Copy> small_vector::New<V<Float32>, Float32> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Float32>) -> Self { V::<T>::from_v_float32(index) }
}

impl<T: Copy> small_vector::New<V<Float64>, Float64> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Float64>) -> Self { V::<T>::from_v_float64(index) }
}

rt::forward!(V<Any> as NewWithIndex<TupleObject>: new(index: V<TupleObject>) -> Self = Self::from_v_object_tuple);
rt::forward!(V<Any> as NewWithIndex<Tuple<Word, Word32>>: new(index: V<Tuple<Word, Word32>>) -> Self = Self::from_v_word);
rt::forward!(V<Any> as NewWithIndex<Tuple<Word32, Any>>: new(index: V<Tuple<Word32, Any>>) -> Self = Self::from_v_word32_tuple);

impl<T: Copy> NewWithIndex<Word32Pair> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Word32Pair>) -> Self { V::<T>::from_v_word32_pair(index) }
}

impl<T: Copy> NewWithIndex<Tuple<Word64, Word32>> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Tuple<Word64, Word32>>) -> Self { V::<T>::from_v_word64_tuple(index) }
}

rt::forward!(V<Any> as NewWithIndex<Word64Pair>: new(index: V<Word64Pair>) -> Self = Self::from_v_word64_pair);

impl<T: Copy> small_vector::New<V<Word>, Word> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Word>) -> Self { V::<T>::from_v(index) }
}

impl<T: Copy> small_vector::New<V<Word32>, Word32> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Word32>) -> Self { V::<T>::from_v_word32_word_with_bits(index) }
}

impl<T: Copy> small_vector::New<V<Word64>, Word64> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Word64>) -> Self { V::<T>::from_v_word64_word_with_bits(index) }
}

rt::forward!(V<AnyFrameState> as turbolev_graph_builder::New<EagerFrameState>: new(index: V<EagerFrameState>) -> Self = Self::from_v_eager_frame_state);
rt::forward!(V<AnyFrameState> as turbolev_graph_builder::New<LazyFrameState>: new(index: V<LazyFrameState>) -> Self = Self::from_v_lazy_frame_state);

impl<T: Copy> small_vector::New<OpIndex, OpIndex> for V<T> {
    #[inline(always)]
    unsafe fn new(index: OpIndex) -> Self { V::<T>::from_op_index(index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalV<T> {
    pub base: OptionalOpIndex,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] OptionalV<T>, base: OptionalOpIndex);

impl<T: Copy> OptionalV<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OptionalOpIndex::new(), _of: PhantomData } }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_v(index: V<T>) -> Self {
        Self { base: OptionalOpIndex::from_op_index(index.base), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn nullopt() -> Self { Self::from_index(OptionalOpIndex::nullopt()) }

    #[inline]
    // DCHECK(has_value() || detail::generating_unreachable_operations());
    pub unsafe fn value(self) -> V<T> { V::cast_op_index(self.base.value()) }

    #[inline]
    pub unsafe fn value_or_invalid(self) -> V<T> { V::cast_op_index(self.base.value_or_invalid()) }

    /// OptionalV<T> is implicitly constructible from plain OptionalOpIndex.
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_index(index: OptionalOpIndex) -> Self { Self { base: index, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_index_op_index(index: OpIndex) -> Self {
        Self { base: OptionalOpIndex::from_op_index(index), _of: PhantomData }
    }
}

/// ConstOrV<> is a generalization of V<> that allows constexpr values
/// (constants) to be passed implicitly. This allows reducers to write things
/// like
///
/// __ word32_add(value, 1)
///
/// instead of having to write
///
/// __ word32_add(value, __ word32_constant(1))
///
/// which makes overall code more compact and easier to read. Functions need to
/// call `resolve` on the assembler in order to convert to V<> (which will then
/// construct the corresponding ConstantOp if the given ConstOrV<> holds a
/// constexpr value).
/// NOTICE: `ConstOrV<T>` can only be used if `v_traits<T>` provides a
/// `constexpr_type`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstOrV<T, C, U = optional_2<C>> {
    pub constant_value: U,
    pub value: V<T>,
    pub _of: PhantomData<(T, C)>,
}

impl<T: Copy, C: Copy> ConstOrV<T, C, optional_2<C>> {
    #[inline]
    pub unsafe fn new(value: C) -> Self {
        Self { constant_value: optional_2::from_value_2(value), value: V::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn is_constant(&self) -> bool { self.constant_value.has_value() }

    #[inline]
    // DCHECK(is_constant());
    pub unsafe fn constant_value(&self) -> C { *self.constant_value.deref() }

    /// ConstOrV<T> is implicitly constructible from plain OpIndex.
    #[inline]
    pub unsafe fn from_op_index(index: OpIndex) -> Self
    where
        __optional_move_assign_base<C>: optional::New,
    {
        Self { constant_value: optional_2::<C>::new(), value: V::from_op_index(index), _of: PhantomData }
    }
}

impl<T: Copy, C: Copy, U: Copy> ConstOrV<T, C, U> {
    /// ConstOrV<T> is implicitly constructible from V<U> iff V<T> is
    /// constructible from V<U>.
    #[inline]
    pub unsafe fn from_v(index: V<T>) -> Self
    where
        U: NewWithZone<nullopt_t, false, (), (), (), false>,
    {
        Self {
            constant_value: <U as NewWithZone<nullopt_t, false, (), (), (), false>>::new(NULLOPT),
            value: index,
            _of: PhantomData,
        }
    }

    #[inline]
    // DCHECK(!is_constant());
    pub unsafe fn value(&self) -> V<T> { self.value }
}

impl ConstOrV<Smi, TaggedSmi, optional_3<TaggedSmi>> {
    #[inline]
    pub unsafe fn is_constant(&self) -> bool { self.constant_value.base.has_value() }

    #[inline]
    // DCHECK(is_constant());
    pub unsafe fn constant_value(&self) -> TaggedSmi { *self.constant_value.deref() }
}

impl<T: Copy, C: Copy> ConstOrV<T, C> {
    #[inline]
    pub unsafe fn is_constant_2(self) -> bool { self.constant_value.has_value() }

    #[inline]
    // DCHECK(!is_constant());
    pub unsafe fn value_2(self) -> V<T> { self.value }
}

impl<C: Copy, T: Copy> NewWithZone<C, false, (), (), (), false> for ConstOrV<T, C, optional_2<C>> {
    #[inline(always)]
    unsafe fn new(value: C) -> Self { ConstOrV::<T, C, optional_2<C>>::new(value) }
}

impl<T: Copy, C: Copy, U: Copy> small_vector::New<V<T>, T> for ConstOrV<T, C, U>
where
    U: NewWithZone<nullopt_t, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(index: V<T>) -> Self { ConstOrV::<T, C, U>::from_v(index) }
}

impl<T: Copy, C: Copy> small_vector::New<OpIndex, OpIndex> for ConstOrV<T, C, optional_2<C>>
where
    __optional_move_assign_base<C>: optional::New,
{
    #[inline(always)]
    unsafe fn new(index: OpIndex) -> Self { ConstOrV::<T, C, optional_2<C>>::from_op_index(index) }
}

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

rt::derives!(ShadowyOpIndex, base: OpIndex);

impl ShadowyOpIndex {
    #[inline]
    pub unsafe fn new(index: OpIndex) -> Self { Self { base: index } }

    #[inline]
    pub unsafe fn to_v<T: Copy>(self) -> V<T> {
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
    pub indices: Vector<OpIndex>,
}

impl ShadowyOpIndexVectorWrapper {
    #[inline]
    pub unsafe fn new(indices: Vector<V<Any>>) -> Self {
        Self { indices: Vector::with_data(indices.data().cast(), indices.size()) }
    }

    #[inline]
    pub unsafe fn from_op_index(indices: Vector<OpIndex>) -> Self { Self { indices } }

    #[inline]
    pub unsafe fn from_op_index_2(indices: Vector<OpIndex>) -> Self { Self { indices: indices.to_vector() } }

    #[inline]
    pub unsafe fn to_op_index_vector(self) -> Vector<OpIndex> {
        // NOLINT(runtime/explicit)
        self.indices
    }

    #[inline]
    pub unsafe fn to_vector(self) -> Vector<V<Any>> {
        // NOLINT(runtime/explicit)
        Vector::with_data(self.indices.data().cast(), self.indices.size())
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
pub unsafe fn absl_hash_value_block_index(h: MixingHashState, idx: Ptr<BlockIndex>) -> MixingHashState {
    HashStateBase::combine_with_value(h, idx.id.p())
}

rt::forward!(BlockIndex as New: new() -> Self = Self::new);
rt::forward!(MixingHashState as AbslHashValueWithIdx<BlockIndex>: absl_hash_value(h: Self, idx: Ptr<BlockIndex>) -> Self = absl_hash_value_block_index);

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
