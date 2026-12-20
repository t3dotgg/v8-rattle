// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/index.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::fast::scope;
use crate::include::v8_local_handle;
use crate::lib::optional::{NULLOPT, nullopt_t, optional};
use crate::lib::ostream::basic_ostream;
use crate::src::base::hashing::{HashValue, hash_value_u32};
use crate::src::base::vector::{ConstVector, Vector};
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
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{
    Union, UnionHeapNumberBigInt, UnionHeapNumberBigInt_2, UnionHeapNumberBigInt_4, UnionHeapNumberString,
    UnionHeapNumberUndefined, UnionHeapObject, UnionWasmCustomMap, UnionWasmNull,
};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmContinuationObject, WasmCustomMap, WasmDispatchTable, WasmDispatchTableForImports, WasmExceptionTag,
    WasmFuncRef, WasmFunctionData, WasmImportData, WasmInternalFunction, WasmNull, WasmStackObject, WasmStringViewIter,
    WasmStruct, WasmTrustedInstanceData,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase, MixingHashState};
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

impl scope::New for OpIndex {
    #[inline(always)]
    unsafe fn new() -> Self { OpIndex::new() }
}

pub trait AbslHashValue<T>: Sized {
    unsafe fn absl_hash_value(h: MixingHashState, idx: *const T) -> MixingHashState;
}

impl AbslHashValue<OpIndex> for MixingHashState {
    #[inline(always)]
    unsafe fn absl_hash_value(h: Self, idx: *const OpIndex) -> Self { absl_hash_value(h, idx) }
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

impl AbslHashValue<OptionalOpIndex> for MixingHashState {
    #[inline(always)]
    unsafe fn absl_hash_value(h: Self, idx: *const OptionalOpIndex) -> Self {
        absl_hash_value_optional_op_index(h, idx)
    }
}

#[inline(always)]
pub unsafe fn print_optional_op_index(os: *mut basic_ostream, idx: OptionalOpIndex) -> *mut basic_ostream {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatWithBits<const BITS: usize> {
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

pub type UntaggedUnionFloat32 = UntaggedUnion<FloatWithBits<32>, FloatWithBits<64>>;

pub type UntaggedUnionWord32 = UntaggedUnion<WordWithBits<32>, WordWithBits<64>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntaggedUnionWord64 {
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

pub type TupleWord = Tuple<UntaggedUnionWord32, WordWithBits<32>>;

pub type TupleWord32Any = Tuple<WordWithBits<32>, Any>;

pub type TupleWord32Word32 = Tuple<WordWithBits<32>, WordWithBits<32>>;

pub type TupleWord64Word32 = Tuple<WordWithBits<64>, WordWithBits<32>>;

pub type TupleWord64Word64 = Tuple<WordWithBits<64>, WordWithBits<64>>;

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
pub struct v_traits_2<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub const V_TRAITS_REP: RegisterRepresentation =
    RegisterRepresentation { base: MaybeRegisterRepresentation { value: maybe_register_representation_enum::TAGGED } };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type VTraitsFixedArray = v_traits<Union<FixedArray, FixedDoubleArray>>;

pub type VTraitsHeapNumber = v_traits<Union<HeapNumber, Undefined>>;

pub type VTraitsNumber = v_traits<Union<Smi, HeapNumber>>;

impl VTraitsFixedArray {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;
}

impl VTraitsHeapNumber {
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

pub type VByteArray = V<Union<ByteArray, FixedArray>>;

pub type VFeedbackVector = V<Union<FeedbackVector, Undefined>>;

pub type VFixedArray = V<Union<FixedArray, FixedDoubleArray>>;

pub type VHeapNumber = V<Union<HeapNumber, Undefined>>;

pub type VNumber = V<Union<Smi, HeapNumber>>;

pub type VStringUndefined = V<Union<String, Undefined>>;

pub type VStringWasmNull = V<Union<String, WasmNull>>;

pub type VWasmArray = V<Union<WasmArray, WasmNull>>;

pub type VWasmStruct = V<Union<WasmStruct, WasmCustomMap>>;

pub type VWasmTrustedInstanceData = V<Union<WasmTrustedInstanceData, WasmImportData>>;

pub type VAny = V<Tuple<Any, Any>>;

pub type VAnyOrNone = V<UntaggedUnion<Any, None_>>;

pub type VAnyFrameState = V<UntaggedUnion<EagerFrameState, LazyFrameState>>;

pub type VUntagged = V<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>;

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
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_string_union_heap_object(index: V<UnionWasmNull>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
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
    pub unsafe fn from_v_context_cell(index: V<ContextCell>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_descriptor_array(index: V<DescriptorArray>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_function_template_info(index: V<FunctionTemplateInfo>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_array_buffer_view(index: V<JSArrayBufferView>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_data_view(index: V<JSDataView>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_generator_object(index: V<JSGeneratorObject>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_global_proxy(index: V<JSGlobalProxy>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_object(index: V<JSObject>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_primitive_wrapper(index: V<JSPrimitiveWrapper>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_receiver(index: V<JSReceiver>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_typed_array(index: V<JSTypedArray>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_weak_collection(index: V<JSWeakCollection>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_protected_fixed_array(index: V<ProtectedFixedArray>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_any(index: V<UnionHeapNumberBigInt>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_smi_union(index: V<UnionHeapNumberString>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_dispatch_table(index: V<WasmDispatchTable>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_dispatch_table_for_imports(index: V<WasmDispatchTableForImports>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_function_data(index: V<WasmFunctionData>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_import_data(index: V<WasmImportData>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_internal_function(index: V<WasmInternalFunction>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_weak_fixed_array(index: V<WeakFixedArray>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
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
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_seq_two_byte_string(index: V<SeqTwoByteString>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }
}

pub static REP_STRING_STATIC: rt::Const<RegisterRepresentation> = rt::Const::new(V::<String>::REP);

impl VFixedArray {
    pub const REP: RegisterRepresentation = VTraitsFixedArray::REP;
}

impl VHeapNumber {
    pub const REP: RegisterRepresentation = VTraitsHeapNumber::REP;
}

impl V<UnionHeapNumberUndefined> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP_2;
}

impl VNumber {
    pub const REP: RegisterRepresentation = V_TRAITS_REP_2;
}

pub static REP_NUMBER_STATIC: rt::Const<RegisterRepresentation> = rt::Const::new(VNumber::REP);

impl V<WasmFuncRef> {
    pub const REP: RegisterRepresentation = V_TRAITS_REP;
}

impl V<FloatWithBits<32>> {
    pub const REP: FloatRepresentation = VTraitsFloat32::REP;
}

pub static REP_FLOAT32_STATIC: rt::Const<FloatRepresentation> = rt::Const::new(V::<FloatWithBits<32>>::REP);

impl V<FloatWithBits<64>> {
    pub const REP: FloatRepresentation = VTraitsFloat64::REP;
}

pub static REP_FLOAT64_STATIC: rt::Const<FloatRepresentation> = rt::Const::new(V::<FloatWithBits<64>>::REP);

impl V<WordWithBits<32>> {
    pub const REP: WordRepresentation = VTraitsWord32::REP;
}

pub static REP_WORD32_STATIC: rt::Const<WordRepresentation> = rt::Const::new(V::<WordWithBits<32>>::REP);

impl V<WordWithBits<64>> {
    pub const REP: WordRepresentation = VTraitsWord64::REP;
}

pub static REP_WORD64_STATIC: rt::Const<WordRepresentation> = rt::Const::new(V::<WordWithBits<64>>::REP);

impl<T: Copy> V<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_v_false(index: V<False>) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_v_true(index: V<True>) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_v_native_context(index: V<NativeContext>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_context(index: V<Context>) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_v_exposed_trusted_object(index: V<ExposedTrustedObject>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_heap_number(index: V<HeapNumber>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_array(index: V<JSArray>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_map(index: V<Map>) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_v_null(index: V<Null>) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_v_shared_function_info(index: V<SharedFunctionInfo>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_string(index: V<String>) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_v_undefined(index: V<Undefined>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_array(index: V<WasmArray>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_custom_map(index: V<WasmCustomMap>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_func_ref(index: V<WasmFuncRef>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_trusted_instance_data(index: V<WasmTrustedInstanceData>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_bigint(index: V<BigInt>) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_v_boolean(index: V<Boolean>) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_v_cons_string(index: V<ConsString>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_fixed_array(index: V<FixedArray>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_heap_object(index: V<HeapObject>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_js_function(index: V<JSFunction>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_name(index: V<Name>) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_v_property_array(index: V<PropertyArray>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_smi(index: V<Smi>) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_v_js_primitive(index: V<UnionHeapNumberBigInt_2>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_numeric(index: V<UnionHeapNumberBigInt_4>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_number(index: VNumber) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_v_string_union_string(index: VStringWasmNull) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_array_union(index: VWasmArray) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_struct_union(index: V<UnionWasmCustomMap>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_exception_tag(index: V<WasmExceptionTag>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_null(index: V<WasmNull>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_stack_object(index: V<WasmStackObject>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_struct(index: V<WasmStruct>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_internalized_string(index: V<InternalizedString>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_object(index: V<Object>) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_v_the_hole(index: V<TheHole>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_continuation_object(index: V<WasmContinuationObject>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_struct_union_2(index: VWasmStruct) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_float32(index: V<FloatWithBits<32>>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_float64(index: V<FloatWithBits<64>>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_word32_pair(index: V<TupleWord32Word32>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_word64_tuple(index: V<TupleWord64Word32>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_float(index: V<UntaggedUnionFloat32>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_untagged(index: VUntagged) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_v(index: V<UntaggedUnionWord32>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_simd128(index: V<WordWithBits<128>>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_word32_word_with_bits(index: V<WordWithBits<32>>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_word64_word_with_bits(index: V<WordWithBits<64>>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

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

impl V<FixedArray> {
    #[inline]
    pub unsafe fn from_v_ephemeron_hash_table(index: V<EphemeronHashTable>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }
}

impl V<UnionHeapNumberBigInt_2> {
    #[inline]
    pub unsafe fn from_v_heap_number_union(index: VHeapNumber) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }
}

impl V<UnionHeapObject> {
    #[inline]
    pub unsafe fn from_v_feedback_cell(index: V<FeedbackCell>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_hash_table_hole(index: V<HashTableHole>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }
}

impl V<Any> {
    #[inline]
    pub unsafe fn from_v_byte_array(index: V<ByteArray>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_fixed_array_union(index: VFixedArray) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_smi_union(index: V<UnionHeapNumberUndefined>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_maybe_object(index: V<UnionHeapObject>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_wasm_string_view_iter(index: V<WasmStringViewIter>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_object_tuple(index: V<TupleObject>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_word(index: V<TupleWord>) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_v_word32_tuple(index: V<TupleWord32Any>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_word64_pair(index: V<TupleWord64Word64>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_any_or_none(index: VAnyOrNone) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_call_target(index: V<UntaggedUnionWord64>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }
}

impl VAnyOrNone {
    #[inline]
    pub unsafe fn from_v_any(index: V<Any>) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }
}

impl VAnyFrameState {
    #[inline]
    pub unsafe fn from_v_eager_frame_state(index: V<EagerFrameState>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_lazy_frame_state(index: V<LazyFrameState>) -> Self {
        Self { base: index.base, _of: std::marker::PhantomData }
    }
}

impl V<UntaggedUnionWord64> {
    #[inline]
    pub unsafe fn from_v_code(index: V<Code>) -> Self { Self { base: index.base, _of: std::marker::PhantomData } }
}

pub trait Rep: Sized {
    unsafe fn value() -> &'static rt::Const<RegisterRepresentation>;
}

pub trait Rep_3: Sized {
    unsafe fn value() -> &'static rt::Const<FloatRepresentation>;
}

pub trait Rep_2: Sized {
    unsafe fn value() -> &'static rt::Const<WordRepresentation>;
}

impl Rep for V<HeapObject> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<RegisterRepresentation> { &REP_HEAP_OBJECT_STATIC }
}

impl Rep for V<Map> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<RegisterRepresentation> { &REP_MAP_STATIC }
}

impl Rep for V<Object> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<RegisterRepresentation> { &REP_OBJECT_STATIC }
}

#[cfg(feature = "builtins")]
impl Rep for V<Smi> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<RegisterRepresentation> { &REP_STATIC }
}

impl Rep for V<String> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<RegisterRepresentation> { &REP_STRING_STATIC }
}

impl Rep for VNumber {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<RegisterRepresentation> { &REP_NUMBER_STATIC }
}

impl Rep_3 for V<FloatWithBits<32>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<FloatRepresentation> { &REP_FLOAT32_STATIC }
}

impl Rep_3 for V<FloatWithBits<64>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<FloatRepresentation> { &REP_FLOAT64_STATIC }
}

impl Rep_2 for V<WordWithBits<32>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<WordRepresentation> { &REP_WORD32_STATIC }
}

impl Rep_2 for V<WordWithBits<64>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<WordRepresentation> { &REP_WORD64_STATIC }
}

impl<T: Copy> scope::New for V<T> {
    #[inline(always)]
    unsafe fn new() -> Self { V::<T>::new() }
}

pub trait New<U>: Sized {
    unsafe fn new(index: V<U>) -> Self;
}

pub trait New_2<U>: Sized {
    unsafe fn new(index: V<U>) -> VAnyFrameState;
}

impl<T: Copy> v8_local_handle::New<V<False>, False> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<False>) -> Self { V::<T>::from_v_false(index) }
}

impl<T: Copy> v8_local_handle::New<V<True>, True> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<True>) -> Self { V::<T>::from_v_true(index) }
}

impl<T: Copy> v8_local_handle::New<V<ExposedTrustedObject>, ExposedTrustedObject> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<ExposedTrustedObject>) -> Self { V::<T>::from_v_exposed_trusted_object(index) }
}

impl<T: Copy> v8_local_handle::New<V<HeapNumber>, HeapNumber> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<HeapNumber>) -> Self { V::<T>::from_v_heap_number(index) }
}

impl<T: Copy> v8_local_handle::New<V<Map>, Map> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Map>) -> Self { V::<T>::from_v_map(index) }
}

impl<T: Copy> v8_local_handle::New<V<Null>, Null> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Null>) -> Self { V::<T>::from_v_null(index) }
}

impl<T: Copy> v8_local_handle::New<V<String>, String> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<String>) -> Self { V::<T>::from_v_string(index) }
}

impl<T: Copy> v8_local_handle::New<V<Undefined>, Undefined> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Undefined>) -> Self { V::<T>::from_v_undefined(index) }
}

impl<T: Copy> v8_local_handle::New<V<WasmCustomMap>, WasmCustomMap> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<WasmCustomMap>) -> Self { V::<T>::from_v_wasm_custom_map(index) }
}

impl<T: Copy> v8_local_handle::New<V<BigInt>, BigInt> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<BigInt>) -> Self { V::<T>::from_v_bigint(index) }
}

impl<T: Copy> v8_local_handle::New<V<Boolean>, Boolean> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Boolean>) -> Self { V::<T>::from_v_boolean(index) }
}

impl<T: Copy> v8_local_handle::New<V<FixedArray>, FixedArray> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<FixedArray>) -> Self { V::<T>::from_v_fixed_array(index) }
}

impl<T: Copy> v8_local_handle::New<V<HeapObject>, HeapObject> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<HeapObject>) -> Self { V::<T>::from_v_heap_object(index) }
}

impl v8_local_handle::New<V<JSGlobalProxy>, JSGlobalProxy> for V<Object> {
    #[inline(always)]
    unsafe fn new(index: V<JSGlobalProxy>) -> Self { V::<Object>::from_v_js_global_proxy(index) }
}

impl v8_local_handle::New<V<JSObject>, JSObject> for V<Object> {
    #[inline(always)]
    unsafe fn new(index: V<JSObject>) -> Self { V::<Object>::from_v_js_object(index) }
}

impl v8_local_handle::New<V<JSReceiver>, JSReceiver> for V<Object> {
    #[inline(always)]
    unsafe fn new(index: V<JSReceiver>) -> Self { V::<Object>::from_v_js_receiver(index) }
}

impl<T: Copy> v8_local_handle::New<V<Smi>, Smi> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Smi>) -> Self { V::<T>::from_v_smi(index) }
}

impl v8_local_handle::New<V<UnionHeapNumberBigInt>, UnionHeapNumberBigInt> for V<Object> {
    #[inline(always)]
    unsafe fn new(index: V<UnionHeapNumberBigInt>) -> Self { V::<Object>::from_v_js_any(index) }
}

impl<T: Copy> v8_local_handle::New<V<UnionHeapNumberBigInt_2>, UnionHeapNumberBigInt_2> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<UnionHeapNumberBigInt_2>) -> Self { V::<T>::from_v_js_primitive(index) }
}

impl<T: Copy> v8_local_handle::New<V<UnionHeapNumberBigInt_4>, UnionHeapNumberBigInt_4> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<UnionHeapNumberBigInt_4>) -> Self { V::<T>::from_v_numeric(index) }
}

impl<T: Copy> v8_local_handle::New<VNumber, Union<Smi, HeapNumber>> for V<T> {
    #[inline(always)]
    unsafe fn new(index: VNumber) -> Self { V::<T>::from_v_number(index) }
}

impl<T: Copy> v8_local_handle::New<V<InternalizedString>, InternalizedString> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<InternalizedString>) -> Self { V::<T>::from_v_internalized_string(index) }
}

impl v8_local_handle::New<V<SeqOneByteString>, SeqOneByteString> for V<String> {
    #[inline(always)]
    unsafe fn new(index: V<SeqOneByteString>) -> Self { V::<String>::from_v_seq_one_byte_string(index) }
}

impl v8_local_handle::New<V<SeqTwoByteString>, SeqTwoByteString> for V<String> {
    #[inline(always)]
    unsafe fn new(index: V<SeqTwoByteString>) -> Self { V::<String>::from_v_seq_two_byte_string(index) }
}

impl<T: Copy> v8_local_handle::New<V<Object>, Object> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<Object>) -> Self { V::<T>::from_v_object(index) }
}

impl<T: Copy> v8_local_handle::New<V<FloatWithBits<32>>, FloatWithBits<32>> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<FloatWithBits<32>>) -> Self { V::<T>::from_v_float32(index) }
}

impl<T: Copy> v8_local_handle::New<V<FloatWithBits<64>>, FloatWithBits<64>> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<FloatWithBits<64>>) -> Self { V::<T>::from_v_float64(index) }
}

impl New<TupleObject> for V<Any> {
    #[inline(always)]
    unsafe fn new(index: V<TupleObject>) -> Self { V::<Any>::from_v_object_tuple(index) }
}

impl New<TupleWord> for V<Any> {
    #[inline(always)]
    unsafe fn new(index: V<TupleWord>) -> Self { V::<Any>::from_v_word(index) }
}

impl New<TupleWord32Any> for V<Any> {
    #[inline(always)]
    unsafe fn new(index: V<TupleWord32Any>) -> Self { V::<Any>::from_v_word32_tuple(index) }
}

impl<T: Copy> New<TupleWord32Word32> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<TupleWord32Word32>) -> Self { V::<T>::from_v_word32_pair(index) }
}

impl<T: Copy> New<TupleWord64Word32> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<TupleWord64Word32>) -> Self { V::<T>::from_v_word64_tuple(index) }
}

impl New<TupleWord64Word64> for V<Any> {
    #[inline(always)]
    unsafe fn new(index: V<TupleWord64Word64>) -> Self { V::<Any>::from_v_word64_pair(index) }
}

impl<T: Copy> v8_local_handle::New<V<UntaggedUnionWord32>, UntaggedUnionWord32> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<UntaggedUnionWord32>) -> Self { V::<T>::from_v(index) }
}

impl<T: Copy> v8_local_handle::New<V<WordWithBits<32>>, WordWithBits<32>> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<WordWithBits<32>>) -> Self { V::<T>::from_v_word32_word_with_bits(index) }
}

impl<T: Copy> v8_local_handle::New<V<WordWithBits<64>>, WordWithBits<64>> for V<T> {
    #[inline(always)]
    unsafe fn new(index: V<WordWithBits<64>>) -> Self { V::<T>::from_v_word64_word_with_bits(index) }
}

impl New_2<EagerFrameState> for VAnyFrameState {
    #[inline(always)]
    unsafe fn new(index: V<EagerFrameState>) -> Self { VAnyFrameState::from_v_eager_frame_state(index) }
}

impl New_2<LazyFrameState> for VAnyFrameState {
    #[inline(always)]
    unsafe fn new(index: V<LazyFrameState>) -> Self { VAnyFrameState::from_v_lazy_frame_state(index) }
}

impl<T: Copy> v8_local_handle::New<OpIndex, OpIndex> for V<T> {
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

pub type ConstOrVFloat32 = ConstOrV<FloatWithBits<32>, f32>;

pub type ConstOrVFloat64 = ConstOrV<FloatWithBits<64>, f64>;

pub type ConstOrVWord32 = ConstOrV<WordWithBits<32>, u32>;

pub type ConstOrVWord64 = ConstOrV<WordWithBits<64>, usize>;

impl<T: Copy, C: Copy> ConstOrV<T, C> {
    #[inline]
    pub unsafe fn new(value: C) -> Self {
        Self { constant_value: optional::<C>::from_v_ref(value), value: V::<T>::new(), _of: std::marker::PhantomData }
    }

    /// ConstOrV<T> is implicitly constructible from V<U> iff V<T> is
    /// constructible from V<U>.
    #[inline]
    pub unsafe fn from_v(index: V<T>) -> Self
    where
        optional<C>: modules_fuzztest::New<nullopt_t, false, (), (), (), false>,
    {
        Self {
            constant_value: <optional<C> as modules_fuzztest::New<nullopt_t, false, (), (), (), false>>::new(NULLOPT),
            value: index,
            _of: std::marker::PhantomData,
        }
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

impl ConstOrVFloat32 {
    /// ConstOrV<T> is implicitly constructible from plain OpIndex.
    #[inline]
    pub unsafe fn from_op_index(index: OpIndex) -> Self {
        Self {
            constant_value: optional::<f32>::new_f32(),
            value: V::<FloatWithBits<32>>::from_op_index(index),
            _of: std::marker::PhantomData,
        }
    }
}

impl ConstOrVFloat64 {
    #[inline]
    pub unsafe fn from_op_index(index: OpIndex) -> Self {
        Self {
            constant_value: optional::<f64>::new_f64(),
            value: V::<FloatWithBits<64>>::from_op_index(index),
            _of: std::marker::PhantomData,
        }
    }
}

impl ConstOrVWord32 {
    #[inline]
    pub unsafe fn from_op_index(index: OpIndex) -> Self {
        Self {
            constant_value: optional::<u32>::new_2(),
            value: V::<WordWithBits<32>>::from_op_index(index),
            _of: std::marker::PhantomData,
        }
    }
}

impl ConstOrVWord64 {
    #[inline]
    pub unsafe fn from_op_index(index: OpIndex) -> Self {
        Self {
            constant_value: optional::<usize>::new_2(),
            value: V::<WordWithBits<64>>::from_op_index(index),
            _of: std::marker::PhantomData,
        }
    }
}

impl<C: Copy, T: Copy> modules_fuzztest::New<C, false, (), (), (), false> for ConstOrV<T, C> {
    #[inline(always)]
    unsafe fn new(value: C) -> Self { ConstOrV::<T, C>::new(value) }
}

impl<T: Copy, C: Copy> v8_local_handle::New<V<T>, T> for ConstOrV<T, C>
where
    optional<C>: modules_fuzztest::New<nullopt_t, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(index: V<T>) -> Self { ConstOrV::<T, C>::from_v(index) }
}

impl v8_local_handle::New<OpIndex, OpIndex> for ConstOrVWord32 {
    #[inline(always)]
    unsafe fn new(index: OpIndex) -> Self { ConstOrVWord32::from_op_index(index) }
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

impl HashValue for OpIndex {
    #[inline(always)]
    unsafe fn hash_value(op: Self) -> usize { hash_value(op) }
}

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
    pub unsafe fn to_js_primitive_v(self) -> V<UnionHeapNumberBigInt_2> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_string_union_v(self) -> VStringUndefined {
        // NOLINT(runtime/explicit)
        VStringUndefined::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_wasm_array_union_v(self) -> VWasmArray {
        // NOLINT(runtime/explicit)
        VWasmArray::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_wasm_struct_union_v(self) -> V<UnionWasmCustomMap> {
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
    pub unsafe fn to_float64_v(self) -> V<FloatWithBits<64>> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_lazy_frame_state_v(self) -> V<LazyFrameState> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_float_v(self) -> V<UntaggedUnionFloat32> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_untagged_v(self) -> VUntagged {
        // NOLINT(runtime/explicit)
        VUntagged::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_word_v(self) -> V<UntaggedUnionWord32> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_call_target_v(self) -> V<UntaggedUnionWord64> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_simd128_v(self) -> V<WordWithBits<128>> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_simd256_v(self) -> V<WordWithBits<256>> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_word32_v(self) -> V<WordWithBits<32>> {
        // NOLINT(runtime/explicit)
        V::cast_op_index(self.base)
    }

    #[inline]
    pub unsafe fn to_word64_v(self) -> V<WordWithBits<64>> {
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

impl scope::New for BlockIndex {
    #[inline(always)]
    unsafe fn new() -> Self { BlockIndex::new() }
}

impl AbslHashValue<BlockIndex> for MixingHashState {
    #[inline(always)]
    unsafe fn absl_hash_value(h: Self, idx: *const BlockIndex) -> Self { absl_hash_value_block_index(h, idx) }
}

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
