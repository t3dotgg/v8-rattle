// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/operator.cc, src/compiler/operator.h

use std::marker::PhantomData;
use std::ptr;
use crate::lib::functional::equal_to;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::string;
use crate::src::base::{flags, string_format};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::hashing::{
    HashValue, HashValueWithId, HashValueWithTransition, HashValueWithValue, hash, hash_combine_with_2_args_2,
};
use crate::src::base::logging::Shl;
use crate::src::common::globals::{BranchHint, CreateArgumentsType};
#[cfg(feature = "v8")]
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
#[cfg(feature = "v8")]
use crate::src::codegen::external_reference::ExternalReference;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
use crate::src::compiler::common_operator::{
    AssertParameters, DeoptimizeParameters, ExitMachineGraphParameters, IfValueParameters, ObjectStateInfo,
    ParameterInfo, RelocatablePtrConstantInfo, SLVerifierHintParameters, SelectParameters, SparseInputMask,
    TypedObjectStateInfo, TypedStateValueInfo,
};
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::FeedbackSource;
#[cfg(feature = "v8")]
use crate::src::compiler::frame_states::FrameStateInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::globals::StackCheckKind;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{MapRef, ScopeInfoRef, SharedFunctionInfoRef};
#[cfg(feature = "v8")]
use crate::src::compiler::js_operator::{
    CallForwardVarargsParameters, CallParameters, CallRuntimeParameters, CloneObjectParameters,
    ConstructForwardVarargsParameters, ConstructParameters, ContextAccess, CreateArrayIteratorParameters,
    CreateArrayParameters, CreateBoundFunctionParameters, CreateCollectionIteratorParameters,
    CreateFunctionContextParameters, CreateGeneratorObjectParameters, CreateLiteralParameters,
    DefineNamedOwnPropertyParameters, EmbeddedHintParameter, FeedbackParameter, ForInParameters, ForOfNextParameters,
    GetIteratorParameters, GetTemplateObjectParameters, JSWasmCallParameters, LoadGlobalParameters, NamedAccess,
    PropertyAccess, SetPrototypePropertiesParameters, StoreGlobalParameters,
};
#[cfg(feature = "v8")]
use crate::src::compiler::machine_operator::{
    AtomicLoadParameters, AtomicStoreParameters, LoadLaneParameters, S128ImmediateParameter, StoreLaneParameters,
};
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::{
    AllocateParameters, BigIntOperationHint, BigIntOperationParameters, CheckFloat64HoleParameters,
    CheckHomomorphicParameters, CheckIfParameters, CheckMapsParameters, CheckMinusZeroParameters, CheckParameters,
    CheckTaggedInputParameters, ElementAccess, ElementsTransition, ElementsTransitionWithMultipleSources,
    FastApiCallParameters, FieldAccess, GrowFastElementsParameters, LoadDictionaryFieldParameters,
    NewArgumentsElementsParameters, NumberOperationParameters, ObjectAccess, SpeculativeBigIntAsNParameters,
    TransitionAndStoreElementParameters, TransitionAndStoreNonNumberElementParameters,
    TransitionAndStoreNumberElementParameters, WasmElementInfo, WasmFieldInfo,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turbofan_types::Type;
#[cfg(feature = "v8")]
use crate::src::compiler::use_info::UseInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_compiler_definitions::WasmTypeCheckConfig;
#[cfg(feature = "v8")]
use crate::src::copies::compiler::operator::{check_range_u32, check_range_u8};
#[cfg(feature = "v8")]
use crate::src::handles::handles::{HandleEqualTo, HandleHash, Handle_2};
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_cell::FeedbackCell;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::utils::boxed_float::Float64;
#[cfg(feature = "v8")]
use crate::src::wasm::struct_types::ArrayType;
#[cfg(feature = "v8")]
use crate::src::zone::zone::{ConstructWithOpcode, ZoneObject};
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use rt::{Place as _, Ptr, Text as _};

/// An operator represents description of the "computation" of a node in the
/// compiler IR. A computation takes values (i.e. data) as input and produces
/// zero or more values as output. The side-effects of a computation must be
/// captured by additional control and data dependencies which are part of the
/// IR graph.
/// Operators are immutable and describe the statically-known parts of a
/// computation. Thus they can be safely shared by many different nodes in the
/// IR graph, or even globally between graphs. Operators can have "static
/// parameters" which are compile-time constant parameters to the operator, such
/// as the name for a named field access, the ID of a runtime function, etc.
/// Static parameters are private to the operator and only semantically
/// meaningful to the operator itself.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator {
    pub vptr: Ptr<rt::Table>,
    pub mnemonic: Ptr<i8>,
    pub opcode: u16,
    pub properties: Flags<OperatorProperty, u8>,
    /// Stored out of order for better field packing.
    pub effect_out: u8,
    pub value_in: u32,
    pub effect_in: u32,
    pub control_in: u32,
    pub value_out: u32,
    pub control_out: u32,
}

/// Properties inform the operator-independent optimizer about legal
/// transformations for nodes that have this operator.
#[cfg(feature = "v8")]
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OperatorProperty {
    NoProperties = 0,
    /// OP(a, b) == OP(b, a) for all inputs.
    Commutative = 1 << 0,
    /// OP(a, OP(b,c)) == OP(OP(a,b), c) for all inputs.
    Associative = 1 << 1,
    /// OP(a); OP(a) == OP(a).
    Idempotent = 1 << 2,
    /// Has no scheduling dependency on Effects
    NoRead = 1 << 3,
    /// Does not modify any Effects and thereby
    /// create new scheduling dependencies.
    NoWrite = 1 << 4,
    /// Can never generate an exception.
    NoThrow = 1 << 5,
    /// Can never generate an eager deoptimization exit.
    NoDeopt = 1 << 6,
    Foldable = 24,
    Eliminatable = 112,
    Kontrol = 120,
    Pure = 124,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PrintVerbosity {
    Verbose,
    Silent,
}

impl PrintVerbosity {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Verbose as i32 || number > Self::Silent as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[cfg(feature = "v8")]
impl Operator {
    #[inline]
    pub unsafe fn destroy(&self) {}

    /// A small integer unique to all instances of a particular kind of operator,
    /// useful for quick matching for specific kinds of operators. For fast access
    /// the opcode is stored directly in the operator object.
    #[inline]
    pub unsafe fn opcode(&self) -> u16 { self.opcode }

    /// Returns a constant string representing the mnemonic of the operator,
    /// without the static parameters. Useful for debugging.
    #[inline]
    pub unsafe fn mnemonic(&self) -> Ptr<i8> { self.mnemonic }

    #[inline(always)]
    pub unsafe fn dyn_equals(&self, that: Ptr<Self>) -> bool {
        ((*self.p().cast::<Ptr<OperatorVtable>>()).equals)(self.p().raw(), that.raw())
    }

    /// Check if this operator equals another operator. Equivalent operators can
    /// be merged, and nodes with equivalent operators and equivalent inputs
    /// can be merged.
    #[inline]
    pub unsafe fn equals(&self, that: Ptr<Self>) -> bool { self.opcode() == that.opcode() }

    #[inline(always)]
    pub unsafe fn dyn_hash_code(&self) -> usize {
        ((*self.p().cast::<Ptr<OperatorVtable>>()).hash_code)(self.p().raw())
    }

    /// Compute a hashcode to speed up equivalence-set checking.
    /// Equal operators should always have equal hashcodes, and unequal operators
    /// should have unequal hashcodes with high probability.
    #[inline]
    pub unsafe fn hash_code(&self) -> usize { rt::zeroed!(hash<u16>).call(self.opcode()) }

    /// Check whether this operator has the given property.
    #[inline]
    pub unsafe fn has_property(&self, property: OperatorProperty) -> bool {
        bitand_4(self.properties(), property).eq_2(property)
    }

    #[inline]
    pub unsafe fn properties(&self) -> Flags<OperatorProperty, u8> { self.properties }

    /// TODO(titzer): convert return values here to size_t.
    #[inline]
    pub unsafe fn value_input_count(&self) -> i32 { self.value_in as i32 }

    #[inline]
    pub unsafe fn effect_input_count(&self) -> i32 { self.effect_in as i32 }

    #[inline]
    pub unsafe fn control_input_count(&self) -> i32 { self.control_in as i32 }

    #[inline]
    pub unsafe fn value_output_count(&self) -> i32 { self.value_out as i32 }

    #[inline]
    pub unsafe fn effect_output_count(&self) -> i32 { self.effect_out as i32 }

    #[inline]
    pub unsafe fn control_output_count(&self) -> i32 { self.control_out as i32 }

    #[inline]
    pub unsafe fn zero_if_eliminatable(properties: Flags<OperatorProperty, u8>) -> usize {
        (if bitand_4(properties, OperatorProperty::Eliminatable).eq_2(OperatorProperty::Eliminatable) {
            0i32
        } else {
            1i32
        }) as usize
    }

    #[inline]
    pub unsafe fn zero_if_no_throw(properties: Flags<OperatorProperty, u8>) -> usize {
        (if bitand_4(properties, OperatorProperty::NoThrow).eq_2(OperatorProperty::NoThrow) { 0i32 } else { 2i32 })
            as usize
    }

    #[inline]
    pub unsafe fn zero_if_pure(properties: Flags<OperatorProperty, u8>) -> usize {
        (if bitand_4(properties, OperatorProperty::Pure).eq_2(OperatorProperty::Pure) { 0i32 } else { 1i32 }) as usize
    }

    // TODO(titzer): API for input and output types, for typechecking graph.

    /// Print the full operator into the given stream, including any
    /// static parameters. Useful for debugging and visualizing the IR.
    #[inline]
    pub unsafe fn print_to(&self, os: Ptr<ostream>, verbose: PrintVerbosity) {
        // We cannot make PrintTo virtual, because default arguments to virtual
        // methods are banned in the style guide.
        self.dyn_print_to_impl(os, verbose);
    }

    #[inline(always)]
    pub unsafe fn dyn_print_to_impl(&self, os: Ptr<ostream>, verbose: PrintVerbosity) {
        ((*self.p().cast::<Ptr<OperatorVtable>>()).print_to_impl)(self.p().raw(), os.raw(), verbose as i32)
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorVtable {
    pub destroy: unsafe fn(*mut Operator),
    pub delete: unsafe fn(*mut Operator),
    pub equals: unsafe fn(*const Operator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const Operator) -> usize,
    pub print_to_impl: unsafe fn(*const Operator, *mut ostream, i32),
}

#[cfg(feature = "v8")]
pub static OPERATOR_VTABLE: rt::Const<(rt::VTable<OperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator>());
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
    },
},));

#[cfg(feature = "v8")]
rt::derives!(Operator as ZoneObject);

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn bitor(lhs: OperatorProperty, rhs: OperatorProperty) -> Flags<OperatorProperty, u8> {
    flags::bitor(<Flags<OperatorProperty, u8>>::from_flag_operator_property(lhs), rhs)
}

/// Default equality function for below Operator1<*> class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

/// Default hashing function for below Operator1<*> class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

/// A templatized implementation of Operator that has one static parameter of
/// type {T} with the proper default equality and hashing functions.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1<T, Pred = OpEqualTo<T>, Hash = OpHash<T>> {
    pub base: Operator,
    pub parameter: T,
    pub _of: PhantomData<(Pred, Hash)>,
}

#[cfg(feature = "v8")]
rt::derives!([T: Copy, Pred: Copy, Hash: Copy] Operator1<T, Pred, Hash>, base: Operator);

#[cfg(feature = "v8")]
impl<T: Copy, Pred: Copy, Hash: Copy> Operator1<T, Pred, Hash> {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }

    #[inline]
    pub unsafe fn cast(op: Ptr<Operator>) -> Ptr<Self> { op.cast() }

    #[inline]
    pub unsafe fn parameter(&self) -> Ptr<T> { self.parameter.p() }

    // For most parameter types, we have only a verbose way to print them, namely
    // ostream << parameter. But for some types it is particularly useful to have
    // a shorter way to print them for the node labels in Turbolizer. The
    // following method can be overridden to provide a concise and a verbose
    // printing of a parameter.

    #[inline]
    pub unsafe fn print_parameter_ostream_2(&self, os: Ptr<ostream>, verbose: PrintVerbosity)
    where
        ostream: Shl<T>,
    {
        print_str(<ostream as Shl<T>>::shl(&print_str(os, c"[".p()), *self.parameter()), c"]".p());
    }

    #[inline]
    pub unsafe fn print_parameter_ostream_3<U: Copy>(&self, os: Ptr<ostream>, verbose: PrintVerbosity)
    where
        Ptr<ostream>: string_format::OpShl<T, U>,
    {
        print_str(
            <Ptr<ostream> as string_format::OpShl<T, U>>::op_shl(print_str(os, c"[".p()), *self.parameter()),
            c"]".p(),
        );
    }

    #[inline]
    pub unsafe fn print_to_impl_ostream_2(&self, os: Ptr<ostream>, verbose: PrintVerbosity)
    where
        ostream: Shl<T>,
    {
        print_str(os, self.mnemonic());
        self.print_parameter_ostream_2(os, verbose);
    }

    #[inline]
    pub unsafe fn print_to_impl_ostream_3<U: Copy>(&self, os: Ptr<ostream>, verbose: PrintVerbosity)
    where
        Ptr<ostream>: string_format::OpShl<T, U>,
    {
        print_str(os, self.mnemonic());
        self.print_parameter_ostream_3::<U>(os, verbose);
    }
}

#[cfg(feature = "v8")]
pub type Operator1FeedbackCell =
    Operator1<Handle_2<FeedbackCell>, OpEqualToHandle<Handle_2<FeedbackCell>>, OpHashHandle<Handle_2<FeedbackCell>>>;

#[cfg(feature = "v8")]
pub type Operator1HeapObject =
    Operator1<Handle_2<HeapObject>, OpEqualToHandle<Handle_2<HeapObject>>, OpHashHandle<Handle_2<HeapObject>>>;

#[cfg(feature = "v8")]
impl<T: Copy> Operator1<T> {
    #[inline]
    pub unsafe fn equals(&self, other: Ptr<Operator>) -> bool
    where
        equal_to<T>: Call<T>,
    {
        if self.opcode() != other.opcode() {
            return false;
        }
        <equal_to<T> as Call<T>>::call(
            &equal_to::<T> { _empty: 0, _of: PhantomData },
            *self.parameter(),
            *Self::cast(other).parameter(),
        )
    }

    #[inline]
    pub unsafe fn equals_2(&self, other: Ptr<Operator>) -> bool
    where
        equal_to<T>: Call<Ptr<T>>,
    {
        if self.opcode() != other.opcode() {
            return false;
        }
        <equal_to<T> as Call<Ptr<T>>>::call(
            &equal_to::<T> { _empty: 0, _of: PhantomData },
            self.parameter(),
            Self::cast(other).parameter(),
        )
    }

    #[inline]
    pub unsafe fn hash_code(&self) -> usize
    where
        T: HashValueWithId,
    {
        hash_combine_with_2_args_2(self.opcode(), hash::<T> { _empty: 0, _of: PhantomData }.call(*self.parameter()))
    }

    #[inline]
    pub unsafe fn hash_code_4<U: Copy>(&self) -> usize
    where
        T: HashValue<U>,
    {
        hash_combine_with_2_args_2(
            self.opcode(),
            hash::<T> { _empty: 0, _of: PhantomData }.call_2::<_, U>(*self.parameter()),
        )
    }

    #[inline]
    pub unsafe fn hash_code_2(&self) -> usize
    where
        Ptr<T>: HashValueWithValue,
    {
        hash_combine_with_2_args_2(self.opcode(), hash::<T> { _empty: 0, _of: PhantomData }.call_3(self.parameter()))
    }

    #[inline]
    pub unsafe fn hash_code_3(&self) -> usize
    where
        T: HashValueWithTransition,
    {
        hash_combine_with_2_args_2(self.opcode(), hash::<T> { _empty: 0, _of: PhantomData }.call_6(self.parameter()))
    }

    #[inline]
    pub unsafe fn print_parameter(&self, os: Ptr<ostream>, verbose: PrintVerbosity)
    where
        Ptr<ostream>: OpShl<T>,
    {
        print_str(<Ptr<ostream> as OpShl<T>>::op_shl(print_str(os, c"[".p()), *self.parameter()), c"]".p());
    }

    #[inline]
    pub unsafe fn print_parameter_ostream(&self, os: Ptr<ostream>, verbose: PrintVerbosity)
    where
        Ptr<ostream>: OpShl<Ptr<T>>,
    {
        print_str(<Ptr<ostream> as OpShl<Ptr<T>>>::op_shl(print_str(os, c"[".p()), self.parameter()), c"]".p());
    }

    #[inline]
    pub unsafe fn print_to_impl(&self, os: Ptr<ostream>, verbose: PrintVerbosity)
    where
        Ptr<ostream>: OpShl<T>,
    {
        print_str(os, self.mnemonic());
        self.print_parameter(os, verbose);
    }

    #[inline]
    pub unsafe fn print_to_impl_ostream(&self, os: Ptr<ostream>, verbose: PrintVerbosity)
    where
        Ptr<ostream>: OpShl<Ptr<T>>,
    {
        print_str(os, self.mnemonic());
        self.print_parameter_ostream(os, verbose);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Operator1<Handle_2<T>, OpEqualToHandle<Handle_2<T>>, OpHashHandle<Handle_2<T>>> {
    #[inline]
    pub unsafe fn equals(&self, other: Ptr<Operator>) -> bool {
        if self.opcode() != other.opcode() {
            return false;
        }
        HandleEqualTo::<T> { _empty: 0, _of: PhantomData }.call(*self.parameter(), *Self::cast(other).parameter())
    }

    #[inline]
    pub unsafe fn hash_code(&self) -> usize {
        hash_combine_with_2_args_2(
            self.opcode(),
            HandleHash::<T> { _empty: 0, _of: PhantomData }.call(*self.parameter()),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Operator1<Ptr<T>> {
    #[inline]
    pub unsafe fn print_parameter_ostream_4(&self, os: Ptr<ostream>, verbose: PrintVerbosity) {
        print_str(print_str(os, c"[".p()).shl_void((*self.parameter()).cast()), c"]".p());
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1Vtable<T, Pred = OpEqualTo<T>, Hash = OpHash<T>> {
    pub destroy: unsafe fn(*mut Operator1<T, Pred, Hash>),
    pub delete: unsafe fn(*mut Operator1<T, Pred, Hash>),
    pub equals: unsafe fn(*const Operator1<T, Pred, Hash>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const Operator1<T, Pred, Hash>) -> usize,
    pub print_to_impl: unsafe fn(*const Operator1<T, Pred, Hash>, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const Operator1<T, Pred, Hash>, *mut ostream, i32),
    pub _of: PhantomData<(Pred, Hash)>,
}

#[cfg(feature = "v8")]
pub type Operator1VtableFeedbackCell = Operator1Vtable<
    Handle_2<FeedbackCell>,
    OpEqualToHandle<Handle_2<FeedbackCell>>,
    OpHashHandle<Handle_2<FeedbackCell>>,
>;

#[cfg(feature = "v8")]
pub type Operator1VtableHeapObject =
    Operator1Vtable<Handle_2<HeapObject>, OpEqualToHandle<Handle_2<HeapObject>>, OpHashHandle<Handle_2<HeapObject>>>;

#[cfg(feature = "v8")]
rt::forward!(Operator1<Ptr<i8>> as ConstructWithOpcode<Ptr<i8>>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: Ptr<i8>) = Self::construct_str);
#[cfg(feature = "v8")]
rt::forward!(Operator1<Ptr<ArrayType>> as ConstructWithOpcode<Ptr<ArrayType>>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: Ptr<ArrayType>) = Self::construct_array_type);
#[cfg(feature = "v8")]
rt::forward!(Operator1<f64, OpEqualToF64, OpHashF64> as ConstructWithOpcode<f64>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: f64) = Self::construct_f64);
#[cfg(feature = "v8")]
rt::forward!(Operator1<f32, OpEqualToF32, OpHashF32> as ConstructWithOpcode<f32>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: f32) = Self::construct_f32);
#[cfg(feature = "v8")]
rt::forward!(Operator1<i32> as ConstructWithOpcode<i32>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: i32) = Self::construct_i32);
#[cfg(feature = "v8")]
rt::forward!(Operator1<isize> as ConstructWithOpcode<isize>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: isize) = Self::construct_isize);
#[cfg(feature = "v8")]
rt::forward!(Operator1<u32> as ConstructWithOpcode<u32>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: u32) = Self::construct_u32);
#[cfg(feature = "v8")]
rt::forward!(Operator1<usize> as ConstructWithOpcode<usize>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: usize) = Self::construct_usize);
#[cfg(feature = "v8")]
rt::forward!(Operator1<AtomicMemoryOrder> as ConstructWithOpcode<AtomicMemoryOrder>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: AtomicMemoryOrder) = Self::construct_atomic_memory_order);
#[cfg(feature = "v8")]
rt::forward!(Operator1<BranchHint> as ConstructWithOpcode<BranchHint>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: BranchHint) = Self::construct_branch_hint);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CreateArgumentsType> as ConstructWithOpcode<CreateArgumentsType>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CreateArgumentsType) = Self::construct_create_arguments_type);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ElementsKind> as ConstructWithOpcode<ElementsKind>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ElementsKind) = Self::construct_elements_kind);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ExternalReference> as ConstructWithOpcode<ExternalReference>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ExternalReference) = Self::construct_external_reference);
#[cfg(feature = "v8")]
rt::forward!(Operator1<Float64> as ConstructWithOpcode<Float64>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: Float64) = Self::construct_float64);
#[cfg(feature = "v8")]
rt::forward!(Operator1FeedbackCell as ConstructWithOpcode<Handle_2<FeedbackCell>>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: Handle_2<FeedbackCell>) = Self::construct_feedback_cell);
#[cfg(feature = "v8")]
rt::forward!(Operator1HeapObject as ConstructWithOpcode<Handle_2<HeapObject>>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: Handle_2<HeapObject>) = Self::construct_heap_object);
#[cfg(feature = "v8")]
rt::forward!(Operator1<MachineRepresentation> as ConstructWithOpcode<MachineRepresentation>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: MachineRepresentation) = Self::construct_machine_representation);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ZoneCompactSet<MapRef>> as ConstructWithOpcode<ZoneCompactSet<MapRef>>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ZoneCompactSet<MapRef>) = Self::construct_map_ref);
#[cfg(feature = "v8")]
rt::forward!(Operator1<TransitionAndStoreElementParameters> as ConstructWithOpcode<TransitionAndStoreElementParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: TransitionAndStoreElementParameters) = Self::construct_transition_and_store_element_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<TransitionAndStoreNonNumberElementParameters> as ConstructWithOpcode<TransitionAndStoreNonNumberElementParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: TransitionAndStoreNonNumberElementParameters) = Self::construct_transition_and_store_non_number_element_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<TransitionAndStoreNumberElementParameters> as ConstructWithOpcode<TransitionAndStoreNumberElementParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: TransitionAndStoreNumberElementParameters) = Self::construct_transition_and_store_number_element_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<AllocateParameters> as ConstructWithOpcode<AllocateParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: AllocateParameters) = Self::construct_allocate_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<AssertParameters> as ConstructWithOpcode<AssertParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: AssertParameters) = Self::construct_assert_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<AtomicLoadParameters> as ConstructWithOpcode<AtomicLoadParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: AtomicLoadParameters) = Self::construct_atomic_load_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<AtomicStoreParameters> as ConstructWithOpcode<AtomicStoreParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: AtomicStoreParameters) = Self::construct_atomic_store_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<BigIntOperationHint> as ConstructWithOpcode<BigIntOperationHint>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: BigIntOperationHint) = Self::construct_bigint_operation_hint);
#[cfg(feature = "v8")]
rt::forward!(Operator1<BigIntOperationParameters> as ConstructWithOpcode<BigIntOperationParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: BigIntOperationParameters) = Self::construct_bigint_operation_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CallForwardVarargsParameters> as ConstructWithOpcode<CallForwardVarargsParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CallForwardVarargsParameters) = Self::construct_call_forward_varargs_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CallParameters> as ConstructWithOpcode<CallParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CallParameters) = Self::construct_call_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CallRuntimeParameters> as ConstructWithOpcode<CallRuntimeParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CallRuntimeParameters) = Self::construct_call_runtime_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CheckFloat64HoleParameters> as ConstructWithOpcode<CheckFloat64HoleParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CheckFloat64HoleParameters) = Self::construct_check_float64_hole_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CheckHomomorphicParameters> as ConstructWithOpcode<CheckHomomorphicParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CheckHomomorphicParameters) = Self::construct_check_homomorphic_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CheckIfParameters> as ConstructWithOpcode<CheckIfParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CheckIfParameters) = Self::construct_check_if_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CheckMapsParameters> as ConstructWithOpcode<CheckMapsParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CheckMapsParameters) = Self::construct_check_maps_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CheckMinusZeroParameters> as ConstructWithOpcode<CheckMinusZeroParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CheckMinusZeroParameters) = Self::construct_check_minus_zero_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CheckParameters> as ConstructWithOpcode<CheckParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CheckParameters) = Self::construct_check_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CheckTaggedInputParameters> as ConstructWithOpcode<CheckTaggedInputParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CheckTaggedInputParameters) = Self::construct_check_tagged_input_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CloneObjectParameters> as ConstructWithOpcode<CloneObjectParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CloneObjectParameters) = Self::construct_clone_object_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ConstructForwardVarargsParameters> as ConstructWithOpcode<ConstructForwardVarargsParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ConstructForwardVarargsParameters) = Self::construct_construct_forward_varargs_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ConstructParameters> as ConstructWithOpcode<ConstructParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ConstructParameters) = Self::construct_construct_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ContextAccess> as ConstructWithOpcode<ContextAccess>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ContextAccess) = Self::construct_context_access);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CreateArrayIteratorParameters> as ConstructWithOpcode<CreateArrayIteratorParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CreateArrayIteratorParameters) = Self::construct_create_array_iterator_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CreateArrayParameters> as ConstructWithOpcode<CreateArrayParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CreateArrayParameters) = Self::construct_create_array_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CreateBoundFunctionParameters> as ConstructWithOpcode<CreateBoundFunctionParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CreateBoundFunctionParameters) = Self::construct_create_bound_function_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CreateCollectionIteratorParameters> as ConstructWithOpcode<CreateCollectionIteratorParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CreateCollectionIteratorParameters) = Self::construct_create_collection_iterator_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CreateFunctionContextParameters> as ConstructWithOpcode<CreateFunctionContextParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CreateFunctionContextParameters) = Self::construct_create_function_context_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CreateGeneratorObjectParameters> as ConstructWithOpcode<CreateGeneratorObjectParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CreateGeneratorObjectParameters) = Self::construct_create_generator_object_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CreateLiteralParameters> as ConstructWithOpcode<CreateLiteralParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CreateLiteralParameters) = Self::construct_create_literal_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<DefineNamedOwnPropertyParameters> as ConstructWithOpcode<DefineNamedOwnPropertyParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: DefineNamedOwnPropertyParameters) = Self::construct_define_named_own_property_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<DeoptimizeParameters> as ConstructWithOpcode<DeoptimizeParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: DeoptimizeParameters) = Self::construct_deoptimize_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ElementAccess> as ConstructWithOpcode<ElementAccess>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ElementAccess) = Self::construct_element_access);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ElementsTransition> as ConstructWithOpcode<ElementsTransition>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ElementsTransition) = Self::construct_elements_transition);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ElementsTransitionWithMultipleSources> as ConstructWithOpcode<ElementsTransitionWithMultipleSources>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ElementsTransitionWithMultipleSources) = Self::construct_elements_transition_with_multiple_sources);
#[cfg(feature = "v8")]
rt::forward!(Operator1<EmbeddedHintParameter> as ConstructWithOpcode<EmbeddedHintParameter>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: EmbeddedHintParameter) = Self::construct_embedded_hint_parameter);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ExitMachineGraphParameters> as ConstructWithOpcode<ExitMachineGraphParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ExitMachineGraphParameters) = Self::construct_exit_machine_graph_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<FastApiCallParameters> as ConstructWithOpcode<FastApiCallParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: FastApiCallParameters) = Self::construct_fast_api_call_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<FeedbackParameter> as ConstructWithOpcode<FeedbackParameter>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: FeedbackParameter) = Self::construct_feedback_parameter);
#[cfg(feature = "v8")]
rt::forward!(Operator1<FeedbackSource> as ConstructWithOpcode<FeedbackSource>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: FeedbackSource) = Self::construct_feedback_source);
#[cfg(feature = "v8")]
rt::forward!(Operator1<FieldAccess> as ConstructWithOpcode<FieldAccess>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: FieldAccess) = Self::construct_field_access);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ForInParameters> as ConstructWithOpcode<ForInParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ForInParameters) = Self::construct_for_in_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ForOfNextParameters> as ConstructWithOpcode<ForOfNextParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ForOfNextParameters) = Self::construct_for_of_next_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<FrameStateInfo> as ConstructWithOpcode<FrameStateInfo>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: FrameStateInfo) = Self::construct_frame_state_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<GetIteratorParameters> as ConstructWithOpcode<GetIteratorParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: GetIteratorParameters) = Self::construct_get_iterator_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<GetTemplateObjectParameters> as ConstructWithOpcode<GetTemplateObjectParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: GetTemplateObjectParameters) = Self::construct_get_template_object_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<GrowFastElementsParameters> as ConstructWithOpcode<GrowFastElementsParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: GrowFastElementsParameters) = Self::construct_grow_fast_elements_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<IfValueParameters> as ConstructWithOpcode<IfValueParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: IfValueParameters) = Self::construct_if_value_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<JSWasmCallParameters> as ConstructWithOpcode<JSWasmCallParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: JSWasmCallParameters) = Self::construct_js_wasm_call_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<LoadDictionaryFieldParameters> as ConstructWithOpcode<LoadDictionaryFieldParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: LoadDictionaryFieldParameters) = Self::construct_load_dictionary_field_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<LoadGlobalParameters> as ConstructWithOpcode<LoadGlobalParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: LoadGlobalParameters) = Self::construct_load_global_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<LoadLaneParameters> as ConstructWithOpcode<LoadLaneParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: LoadLaneParameters) = Self::construct_load_lane_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<NamedAccess> as ConstructWithOpcode<NamedAccess>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: NamedAccess) = Self::construct_named_access);
#[cfg(feature = "v8")]
rt::forward!(Operator1<NewArgumentsElementsParameters> as ConstructWithOpcode<NewArgumentsElementsParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: NewArgumentsElementsParameters) = Self::construct_new_arguments_elements_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<NumberOperationParameters> as ConstructWithOpcode<NumberOperationParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: NumberOperationParameters) = Self::construct_number_operation_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ObjectAccess> as ConstructWithOpcode<ObjectAccess>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ObjectAccess) = Self::construct_object_access);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ObjectStateInfo> as ConstructWithOpcode<ObjectStateInfo>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ObjectStateInfo) = Self::construct_object_state_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ParameterInfo> as ConstructWithOpcode<ParameterInfo>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ParameterInfo) = Self::construct_parameter_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<PropertyAccess> as ConstructWithOpcode<PropertyAccess>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: PropertyAccess) = Self::construct_property_access);
#[cfg(feature = "v8")]
rt::forward!(Operator1<RelocatablePtrConstantInfo> as ConstructWithOpcode<RelocatablePtrConstantInfo>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: RelocatablePtrConstantInfo) = Self::construct_relocatable_ptr_constant_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<SLVerifierHintParameters> as ConstructWithOpcode<SLVerifierHintParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: SLVerifierHintParameters) = Self::construct_sl_verifier_hint_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ScopeInfoRef> as ConstructWithOpcode<ScopeInfoRef>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ScopeInfoRef) = Self::construct_scope_info_ref);
#[cfg(feature = "v8")]
rt::forward!(Operator1<SelectParameters> as ConstructWithOpcode<SelectParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: SelectParameters) = Self::construct_select_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<SetPrototypePropertiesParameters> as ConstructWithOpcode<SetPrototypePropertiesParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: SetPrototypePropertiesParameters) = Self::construct_set_prototype_properties_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<SharedFunctionInfoRef> as ConstructWithOpcode<SharedFunctionInfoRef>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: SharedFunctionInfoRef) = Self::construct_shared_function_info_ref);
#[cfg(feature = "v8")]
rt::forward!(Operator1<S128ImmediateParameter> as ConstructWithOpcode<S128ImmediateParameter>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: S128ImmediateParameter) = Self::construct_s128_immediate_parameter);
#[cfg(feature = "v8")]
rt::forward!(Operator1<SparseInputMask> as ConstructWithOpcode<SparseInputMask>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: SparseInputMask) = Self::construct_sparse_input_mask);
#[cfg(feature = "v8")]
rt::forward!(Operator1<SpeculativeBigIntAsNParameters> as ConstructWithOpcode<SpeculativeBigIntAsNParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: SpeculativeBigIntAsNParameters) = Self::construct_speculative_bigint_as_n_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<StackCheckKind> as ConstructWithOpcode<StackCheckKind>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: StackCheckKind) = Self::construct_stack_check_kind);
#[cfg(feature = "v8")]
rt::forward!(Operator1<StoreGlobalParameters> as ConstructWithOpcode<StoreGlobalParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: StoreGlobalParameters) = Self::construct_store_global_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<StoreLaneParameters> as ConstructWithOpcode<StoreLaneParameters>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: StoreLaneParameters) = Self::construct_store_lane_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<Type> as ConstructWithOpcode<Type>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: Type) = Self::construct_type);
#[cfg(feature = "v8")]
rt::forward!(Operator1<TypedObjectStateInfo> as ConstructWithOpcode<TypedObjectStateInfo>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: TypedObjectStateInfo) = Self::construct_typed_object_state_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<TypedStateValueInfo> as ConstructWithOpcode<TypedStateValueInfo>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: TypedStateValueInfo) = Self::construct_typed_state_value_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<UseInfo> as ConstructWithOpcode<UseInfo>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: UseInfo) = Self::construct_use_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<WasmElementInfo> as ConstructWithOpcode<WasmElementInfo>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: WasmElementInfo) = Self::construct_wasm_element_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<WasmFieldInfo> as ConstructWithOpcode<WasmFieldInfo>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: WasmFieldInfo) = Self::construct_wasm_field_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<WasmTypeCheckConfig> as ConstructWithOpcode<WasmTypeCheckConfig>: construct(&self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: Ptr<i8>, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: WasmTypeCheckConfig) = Self::construct_wasm_type_check_config);

pub trait Call<T>: Sized {
    unsafe fn call(&self, __x: T, __y: T) -> bool;
}

pub trait OpShl<T>: Sized {
    unsafe fn op_shl(os: Ptr<ostream>, opcode: T) -> Ptr<ostream>;
}

/// Helper to extract parameters from Operator1<*> operator.
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn op_parameter<T: Copy, U: Copy, V: Copy>(op: Ptr<Operator>) -> Ptr<T> {
    Operator1::<T, U, V>::cast(op).parameter()
}

/// NOTE: We have to be careful to use the right equal/hash functions below, for
/// float/double we always use the ones operating on the bit level, for Handle<>
/// we always use the ones operating on the location level.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualToF32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHashF32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualToF64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHashF64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualToHandle<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHashHandle<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "v8")]
impl Operator {
    /// Constructor.
    pub unsafe fn construct(
        &self,
        opcode: u16,
        properties: Flags<OperatorProperty, u8>,
        mnemonic: Ptr<i8>,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
    ) {
        self.m().vptr = Ptr::new(rt::table!(OPERATOR_VTABLE));
        self.m().mnemonic = mnemonic;
        self.m().opcode = opcode;
        self.m().properties = properties;
        self.m().effect_out = check_range_u8(effect_out);
        self.m().value_in = check_range_u32(value_in);
        self.m().effect_in = check_range_u32(effect_in);
        self.m().control_in = check_range_u32(control_in);
        self.m().value_out = check_range_u32(value_out);
        self.m().control_out = check_range_u32(control_out);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn print_operator(os: Ptr<ostream>, op: Ptr<Operator>) -> Ptr<ostream> {
    op.print_to(os, PrintVerbosity::Verbose);
    os
}

#[cfg(feature = "v8")]
impl Operator {
    pub unsafe fn print_to_impl(&self, os: Ptr<ostream>, verbose: PrintVerbosity) { print_str(os, self.mnemonic()); }

    pub unsafe fn print_props_to(&self, os: Ptr<ostream>) {
        rt::scoped!(string, separator = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        if self.has_property(OperatorProperty::Commutative) {
            print_string(os, separator.p());
            print_str(os, c"Commutative".p());
            separator.assign_str_2(c", ".p());
        }
        if self.has_property(OperatorProperty::Associative) {
            print_string(os, separator.p());
            print_str(os, c"Associative".p());
            separator.assign_str_2(c", ".p());
        }
        if self.has_property(OperatorProperty::Idempotent) {
            print_string(os, separator.p());
            print_str(os, c"Idempotent".p());
            separator.assign_str_2(c", ".p());
        }
        if self.has_property(OperatorProperty::NoRead) {
            print_string(os, separator.p());
            print_str(os, c"NoRead".p());
            separator.assign_str_2(c", ".p());
        }
        if self.has_property(OperatorProperty::NoWrite) {
            print_string(os, separator.p());
            print_str(os, c"NoWrite".p());
            separator.assign_str_2(c", ".p());
        }
        if self.has_property(OperatorProperty::NoThrow) {
            print_string(os, separator.p());
            print_str(os, c"NoThrow".p());
            separator.assign_str_2(c", ".p());
        }
        if self.has_property(OperatorProperty::NoDeopt) {
            print_string(os, separator.p());
            print_str(os, c"NoDeopt".p());
            separator.assign_str_2(c", ".p());
        }
    }
}
