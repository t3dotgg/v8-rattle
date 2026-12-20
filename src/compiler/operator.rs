// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/operator.cc, src/compiler/operator.h

use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::string;
use crate::src::base::flags;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::hashing::hash;
use crate::src::base::logging::Shl;
use crate::src::base::string_format::PrintArrayType;
use crate::src::common::globals::{BranchHint, CreateArgumentsType};
use crate::src::handles::handles::Handle;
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
    pub vptr: *const rt::Table,
    pub mnemonic: *const i8,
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
    pub unsafe fn destroy(this: *mut Self) {}

    /// A small integer unique to all instances of a particular kind of operator,
    /// useful for quick matching for specific kinds of operators. For fast access
    /// the opcode is stored directly in the operator object.
    #[inline]
    pub unsafe fn opcode(this: *const Self) -> u16 { (*this).opcode }

    /// Returns a constant string representing the mnemonic of the operator,
    /// without the static parameters. Useful for debugging.
    #[inline]
    pub unsafe fn mnemonic(this: *const Self) -> *const i8 { (*this).mnemonic }

    #[inline(always)]
    pub unsafe fn dyn_equals(this: *const Self, that: *const Self) -> bool {
        ((**(this as *const *const OperatorVtable)).equals)(this, that)
    }

    /// Check if this operator equals another operator. Equivalent operators can
    /// be merged, and nodes with equivalent operators and equivalent inputs
    /// can be merged.
    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const Self) -> bool { Self::opcode(this) == Self::opcode(that) }

    #[inline(always)]
    pub unsafe fn dyn_hash_code(this: *const Self) -> usize {
        ((**(this as *const *const OperatorVtable)).hash_code)(this)
    }

    /// Compute a hashcode to speed up equivalence-set checking.
    /// Equal operators should always have equal hashcodes, and unequal operators
    /// should have unequal hashcodes with high probability.
    #[inline]
    pub unsafe fn hash_code(this: *const Self) -> usize { rt::zeroed!(hash<u16>).call(Self::opcode(this)) }

    /// Check whether this operator has the given property.
    #[inline]
    pub unsafe fn has_property(this: *const Self, property: OperatorProperty) -> bool {
        bitand_4::<OperatorProperty, u8>(Self::properties(this), property).eq_2(property)
    }

    #[inline]
    pub unsafe fn properties(this: *const Self) -> Flags<OperatorProperty, u8> { (*this).properties }

    /// TODO(titzer): convert return values here to size_t.
    #[inline]
    pub unsafe fn value_input_count(this: *const Self) -> i32 { (*this).value_in as i32 }

    #[inline]
    pub unsafe fn effect_input_count(this: *const Self) -> i32 { (*this).effect_in as i32 }

    #[inline]
    pub unsafe fn control_input_count(this: *const Self) -> i32 { (*this).control_in as i32 }

    #[inline]
    pub unsafe fn value_output_count(this: *const Self) -> i32 { (*this).value_out as i32 }

    #[inline]
    pub unsafe fn effect_output_count(this: *const Self) -> i32 { (*this).effect_out as i32 }

    #[inline]
    pub unsafe fn control_output_count(this: *const Self) -> i32 { (*this).control_out as i32 }

    #[inline]
    pub unsafe fn zero_if_eliminatable(properties: Flags<OperatorProperty, u8>) -> usize {
        (if bitand_4::<OperatorProperty, u8>(properties, OperatorProperty::Eliminatable)
            .eq_2(OperatorProperty::Eliminatable)
        {
            0i32
        } else {
            1i32
        }) as usize
    }

    #[inline]
    pub unsafe fn zero_if_no_throw(properties: Flags<OperatorProperty, u8>) -> usize {
        (if bitand_4::<OperatorProperty, u8>(properties, OperatorProperty::NoThrow).eq_2(OperatorProperty::NoThrow) {
            0i32
        } else {
            2i32
        }) as usize
    }

    #[inline]
    pub unsafe fn zero_if_pure(properties: Flags<OperatorProperty, u8>) -> usize {
        (if bitand_4::<OperatorProperty, u8>(properties, OperatorProperty::Pure).eq_2(OperatorProperty::Pure) {
            0i32
        } else {
            1i32
        }) as usize
    }

    // TODO(titzer): API for input and output types, for typechecking graph.

    /// Print the full operator into the given stream, including any
    /// static parameters. Useful for debugging and visualizing the IR.
    #[inline]
    pub unsafe fn print_to(this: *const Self, os: *mut ostream, verbose: PrintVerbosity) {
        // We cannot make PrintTo virtual, because default arguments to virtual
        // methods are banned in the style guide.
        Self::dyn_print_to_impl(this, os, verbose);
    }

    #[inline(always)]
    pub unsafe fn dyn_print_to_impl(this: *const Self, os: *mut ostream, verbose: PrintVerbosity) {
        ((**(this as *const *const OperatorVtable)).print_to_impl)(this, os, verbose as i32)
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
    type_info: std::ptr::null(),
    slots: OperatorVtable {
        destroy: Operator::destroy,
        delete: |p0| unsafe {
            Operator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator>());
        },
        equals: Operator::equals,
        hash_code: Operator::hash_code,
        print_to_impl: |p0, p1, p2| unsafe { Operator::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2)) },
    },
},));

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn bitor(lhs: OperatorProperty, rhs: OperatorProperty) -> Flags<OperatorProperty, u8> {
    flags::bitor::<OperatorProperty, u8>(<Flags<OperatorProperty, u8>>::from_flag_operator_property(lhs), rhs)
}

/// Default equality function for below Operator1<*> class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

/// Default hashing function for below Operator1<*> class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

/// A templatized implementation of Operator that has one static parameter of
/// type {T} with the proper default equality and hashing functions.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1<T, Pred = OpEqualTo<T>, Hash = OpHash<T>> {
    pub base: Operator,
    pub parameter: T,
    pub _of: std::marker::PhantomData<(Pred, Hash)>,
}

#[cfg(feature = "v8")]
pub type Operator1FeedbackCell =
    Operator1<Handle<FeedbackCell>, OpEqualToHandle<Handle<FeedbackCell>>, OpHashHandle<Handle<FeedbackCell>>>;

#[cfg(feature = "v8")]
pub type Operator1HeapObject =
    Operator1<Handle<HeapObject>, OpEqualToHandle<Handle<HeapObject>>, OpHashHandle<Handle<HeapObject>>>;

#[cfg(feature = "v8")]
impl<T: Copy, Pred: Copy, Hash: Copy> Operator1<T, Pred, Hash> {
    #[inline]
    pub unsafe fn cast(op: *const Operator) -> *const Self { op as *const Self }

    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const T { &raw const (*this).parameter }

    // For most parameter types, we have only a verbose way to print them, namely
    // ostream << parameter. But for some types it is particularly useful to have
    // a shorter way to print them for the node labels in Turbolizer. The
    // following method can be overridden to provide a concise and a verbose
    // printing of a parameter.

    #[inline]
    pub unsafe fn print_parameter_ostream_2(this: *const Self, os: *mut ostream, verbose: PrintVerbosity)
    where
        ostream: Shl<T>,
    {
        print_str(<ostream as Shl<T>>::shl(print_str(os, c"[".as_ptr()), *Self::parameter(this)), c"]".as_ptr());
    }

    #[inline]
    pub unsafe fn print_parameter_ostream_3<U: Copy>(this: *const Self, os: *mut ostream, verbose: PrintVerbosity)
    where
        *mut ostream: PrintArrayType<T, U>,
    {
        print_str(
            <*mut ostream as PrintArrayType<T, U>>::print_array_type(
                print_str(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn print_to_impl_ostream_2(this: *const Self, os: *mut ostream, verbose: PrintVerbosity)
    where
        ostream: Shl<T>,
    {
        print_str(os, Operator::mnemonic(this as *const Operator));
        Self::print_parameter_ostream_2(this, os, verbose);
    }

    #[inline]
    pub unsafe fn print_to_impl_ostream_3<U: Copy>(this: *const Self, os: *mut ostream, verbose: PrintVerbosity)
    where
        *mut ostream: PrintArrayType<T, U>,
    {
        print_str(os, Operator::mnemonic(this as *const Operator));
        Self::print_parameter_ostream_3::<U>(this, os, verbose);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Operator1<*const T> {
    #[inline]
    pub unsafe fn print_parameter_ostream_4(this: *const Self, os: *mut ostream, verbose: PrintVerbosity) {
        print_str(
            ostream::shl_void(print_str(os, c"[".as_ptr()), *Self::parameter(this) as *const rt::c_void),
            c"]".as_ptr(),
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Operator1<T> {
    #[inline]
    pub unsafe fn print_parameter(this: *const Self, os: *mut ostream, verbose: PrintVerbosity)
    where
        *mut ostream: PrintOpcode<T>,
    {
        print_str(
            <*mut ostream as PrintOpcode<T>>::print_opcode(print_str(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn print_parameter_ostream(this: *const Self, os: *mut ostream, verbose: PrintVerbosity)
    where
        *mut ostream: PrintOpcode<*const T>,
    {
        print_str(
            <*mut ostream as PrintOpcode<*const T>>::print_opcode(print_str(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn print_to_impl(this: *const Self, os: *mut ostream, verbose: PrintVerbosity)
    where
        *mut ostream: PrintOpcode<T>,
    {
        print_str(os, Operator::mnemonic(this as *const Operator));
        Self::print_parameter(this, os, verbose);
    }

    #[inline]
    pub unsafe fn print_to_impl_ostream(this: *const Self, os: *mut ostream, verbose: PrintVerbosity)
    where
        *mut ostream: PrintOpcode<*const T>,
    {
        print_str(os, Operator::mnemonic(this as *const Operator));
        Self::print_parameter_ostream(this, os, verbose);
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
    pub _of: std::marker::PhantomData<(Pred, Hash)>,
}

#[cfg(feature = "v8")]
pub type Operator1VtableFeedbackCell =
    Operator1Vtable<Handle<FeedbackCell>, OpEqualToHandle<Handle<FeedbackCell>>, OpHashHandle<Handle<FeedbackCell>>>;

#[cfg(feature = "v8")]
pub type Operator1VtableHeapObject =
    Operator1Vtable<Handle<HeapObject>, OpEqualToHandle<Handle<HeapObject>>, OpHashHandle<Handle<HeapObject>>>;

#[cfg(feature = "v8")]
rt::forward!(Operator1<*const i8> as ConstructWithOpcode<*const i8>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: *const i8) = <Operator1<*const i8>>::construct_str);
#[cfg(feature = "v8")]
rt::forward!(Operator1<*const ArrayType> as ConstructWithOpcode<*const ArrayType>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: *const ArrayType) = <Operator1<*const ArrayType>>::construct_array_type);
#[cfg(feature = "v8")]
rt::forward!(Operator1<f64, OpEqualToF64, OpHashF64> as ConstructWithOpcode<f64>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: f64) = Operator1::<f64, OpEqualToF64, OpHashF64>::construct_f64);
#[cfg(feature = "v8")]
rt::forward!(Operator1<f32, OpEqualToF32, OpHashF32> as ConstructWithOpcode<f32>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: f32) = Operator1::<f32, OpEqualToF32, OpHashF32>::construct_f32);
#[cfg(feature = "v8")]
rt::forward!(Operator1<i32> as ConstructWithOpcode<i32>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: i32) = <Operator1<i32>>::construct_i32);
#[cfg(feature = "v8")]
rt::forward!(Operator1<isize> as ConstructWithOpcode<isize>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: isize) = <Operator1<isize>>::construct_isize);
#[cfg(feature = "v8")]
rt::forward!(Operator1<u32> as ConstructWithOpcode<u32>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: u32) = <Operator1<u32>>::construct_u32);
#[cfg(feature = "v8")]
rt::forward!(Operator1<usize> as ConstructWithOpcode<usize>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: usize) = <Operator1<usize>>::construct_usize);
#[cfg(feature = "v8")]
rt::forward!(Operator1<AtomicMemoryOrder> as ConstructWithOpcode<AtomicMemoryOrder>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: AtomicMemoryOrder) = <Operator1<AtomicMemoryOrder>>::construct_atomic_memory_order);
#[cfg(feature = "v8")]
rt::forward!(Operator1<BranchHint> as ConstructWithOpcode<BranchHint>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: BranchHint) = <Operator1<BranchHint>>::construct_branch_hint);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CreateArgumentsType> as ConstructWithOpcode<CreateArgumentsType>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CreateArgumentsType) = <Operator1<CreateArgumentsType>>::construct_create_arguments_type);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ElementsKind> as ConstructWithOpcode<ElementsKind>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ElementsKind) = <Operator1<ElementsKind>>::construct_elements_kind);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ExternalReference> as ConstructWithOpcode<ExternalReference>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ExternalReference) = <Operator1<ExternalReference>>::construct_external_reference);
#[cfg(feature = "v8")]
rt::forward!(Operator1<Float64> as ConstructWithOpcode<Float64>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: Float64) = <Operator1<Float64>>::construct_float64);
#[cfg(feature = "v8")]
rt::forward!(Operator1FeedbackCell as ConstructWithOpcode<Handle<FeedbackCell>>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: Handle<FeedbackCell>) = Self::construct_feedback_cell);
#[cfg(feature = "v8")]
rt::forward!(Operator1HeapObject as ConstructWithOpcode<Handle<HeapObject>>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: Handle<HeapObject>) = Self::construct_heap_object);
#[cfg(feature = "v8")]
rt::forward!(Operator1<MachineRepresentation> as ConstructWithOpcode<MachineRepresentation>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: MachineRepresentation) = <Operator1<MachineRepresentation>>::construct_machine_representation);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ZoneCompactSet<MapRef>> as ConstructWithOpcode<ZoneCompactSet<MapRef>>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ZoneCompactSet<MapRef>) = <Operator1<ZoneCompactSet<MapRef>>>::construct_map_ref);
#[cfg(feature = "v8")]
rt::forward!(Operator1<TransitionAndStoreElementParameters> as ConstructWithOpcode<TransitionAndStoreElementParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: TransitionAndStoreElementParameters) = <Operator1<TransitionAndStoreElementParameters>>::construct_transition_and_store_element_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<TransitionAndStoreNonNumberElementParameters> as ConstructWithOpcode<TransitionAndStoreNonNumberElementParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: TransitionAndStoreNonNumberElementParameters) = <Operator1<TransitionAndStoreNonNumberElementParameters>>::construct_transition_and_store_non_number_element_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<TransitionAndStoreNumberElementParameters> as ConstructWithOpcode<TransitionAndStoreNumberElementParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: TransitionAndStoreNumberElementParameters) = <Operator1<TransitionAndStoreNumberElementParameters>>::construct_transition_and_store_number_element_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<AllocateParameters> as ConstructWithOpcode<AllocateParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: AllocateParameters) = <Operator1<AllocateParameters>>::construct_allocate_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<AssertParameters> as ConstructWithOpcode<AssertParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: AssertParameters) = <Operator1<AssertParameters>>::construct_assert_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<AtomicLoadParameters> as ConstructWithOpcode<AtomicLoadParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: AtomicLoadParameters) = <Operator1<AtomicLoadParameters>>::construct_atomic_load_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<AtomicStoreParameters> as ConstructWithOpcode<AtomicStoreParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: AtomicStoreParameters) = <Operator1<AtomicStoreParameters>>::construct_atomic_store_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<BigIntOperationHint> as ConstructWithOpcode<BigIntOperationHint>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: BigIntOperationHint) = <Operator1<BigIntOperationHint>>::construct_bigint_operation_hint);
#[cfg(feature = "v8")]
rt::forward!(Operator1<BigIntOperationParameters> as ConstructWithOpcode<BigIntOperationParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: BigIntOperationParameters) = <Operator1<BigIntOperationParameters>>::construct_bigint_operation_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CallForwardVarargsParameters> as ConstructWithOpcode<CallForwardVarargsParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CallForwardVarargsParameters) = <Operator1<CallForwardVarargsParameters>>::construct_call_forward_varargs_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CallParameters> as ConstructWithOpcode<CallParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CallParameters) = <Operator1<CallParameters>>::construct_call_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CallRuntimeParameters> as ConstructWithOpcode<CallRuntimeParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CallRuntimeParameters) = <Operator1<CallRuntimeParameters>>::construct_call_runtime_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CheckFloat64HoleParameters> as ConstructWithOpcode<CheckFloat64HoleParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CheckFloat64HoleParameters) = <Operator1<CheckFloat64HoleParameters>>::construct_check_float64_hole_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CheckHomomorphicParameters> as ConstructWithOpcode<CheckHomomorphicParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CheckHomomorphicParameters) = <Operator1<CheckHomomorphicParameters>>::construct_check_homomorphic_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CheckIfParameters> as ConstructWithOpcode<CheckIfParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CheckIfParameters) = <Operator1<CheckIfParameters>>::construct_check_if_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CheckMapsParameters> as ConstructWithOpcode<CheckMapsParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CheckMapsParameters) = <Operator1<CheckMapsParameters>>::construct_check_maps_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CheckMinusZeroParameters> as ConstructWithOpcode<CheckMinusZeroParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CheckMinusZeroParameters) = <Operator1<CheckMinusZeroParameters>>::construct_check_minus_zero_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CheckParameters> as ConstructWithOpcode<CheckParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CheckParameters) = <Operator1<CheckParameters>>::construct_check_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CheckTaggedInputParameters> as ConstructWithOpcode<CheckTaggedInputParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CheckTaggedInputParameters) = <Operator1<CheckTaggedInputParameters>>::construct_check_tagged_input_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CloneObjectParameters> as ConstructWithOpcode<CloneObjectParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CloneObjectParameters) = <Operator1<CloneObjectParameters>>::construct_clone_object_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ConstructForwardVarargsParameters> as ConstructWithOpcode<ConstructForwardVarargsParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ConstructForwardVarargsParameters) = <Operator1<ConstructForwardVarargsParameters>>::construct_construct_forward_varargs_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ConstructParameters> as ConstructWithOpcode<ConstructParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ConstructParameters) = <Operator1<ConstructParameters>>::construct_construct_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ContextAccess> as ConstructWithOpcode<ContextAccess>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ContextAccess) = <Operator1<ContextAccess>>::construct_context_access);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CreateArrayIteratorParameters> as ConstructWithOpcode<CreateArrayIteratorParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CreateArrayIteratorParameters) = <Operator1<CreateArrayIteratorParameters>>::construct_create_array_iterator_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CreateArrayParameters> as ConstructWithOpcode<CreateArrayParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CreateArrayParameters) = <Operator1<CreateArrayParameters>>::construct_create_array_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CreateBoundFunctionParameters> as ConstructWithOpcode<CreateBoundFunctionParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CreateBoundFunctionParameters) = <Operator1<CreateBoundFunctionParameters>>::construct_create_bound_function_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CreateCollectionIteratorParameters> as ConstructWithOpcode<CreateCollectionIteratorParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CreateCollectionIteratorParameters) = <Operator1<CreateCollectionIteratorParameters>>::construct_create_collection_iterator_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CreateFunctionContextParameters> as ConstructWithOpcode<CreateFunctionContextParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CreateFunctionContextParameters) = <Operator1<CreateFunctionContextParameters>>::construct_create_function_context_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CreateGeneratorObjectParameters> as ConstructWithOpcode<CreateGeneratorObjectParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CreateGeneratorObjectParameters) = <Operator1<CreateGeneratorObjectParameters>>::construct_create_generator_object_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<CreateLiteralParameters> as ConstructWithOpcode<CreateLiteralParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: CreateLiteralParameters) = <Operator1<CreateLiteralParameters>>::construct_create_literal_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<DefineNamedOwnPropertyParameters> as ConstructWithOpcode<DefineNamedOwnPropertyParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: DefineNamedOwnPropertyParameters) = <Operator1<DefineNamedOwnPropertyParameters>>::construct_define_named_own_property_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<DeoptimizeParameters> as ConstructWithOpcode<DeoptimizeParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: DeoptimizeParameters) = <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ElementAccess> as ConstructWithOpcode<ElementAccess>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ElementAccess) = <Operator1<ElementAccess>>::construct_element_access);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ElementsTransition> as ConstructWithOpcode<ElementsTransition>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ElementsTransition) = <Operator1<ElementsTransition>>::construct_elements_transition);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ElementsTransitionWithMultipleSources> as ConstructWithOpcode<ElementsTransitionWithMultipleSources>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ElementsTransitionWithMultipleSources) = <Operator1<ElementsTransitionWithMultipleSources>>::construct_elements_transition_with_multiple_sources);
#[cfg(feature = "v8")]
rt::forward!(Operator1<EmbeddedHintParameter> as ConstructWithOpcode<EmbeddedHintParameter>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: EmbeddedHintParameter) = <Operator1<EmbeddedHintParameter>>::construct_embedded_hint_parameter);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ExitMachineGraphParameters> as ConstructWithOpcode<ExitMachineGraphParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ExitMachineGraphParameters) = <Operator1<ExitMachineGraphParameters>>::construct_exit_machine_graph_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<FastApiCallParameters> as ConstructWithOpcode<FastApiCallParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: FastApiCallParameters) = <Operator1<FastApiCallParameters>>::construct_fast_api_call_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<FeedbackParameter> as ConstructWithOpcode<FeedbackParameter>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: FeedbackParameter) = <Operator1<FeedbackParameter>>::construct_feedback_parameter);
#[cfg(feature = "v8")]
rt::forward!(Operator1<FeedbackSource> as ConstructWithOpcode<FeedbackSource>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: FeedbackSource) = <Operator1<FeedbackSource>>::construct_feedback_source);
#[cfg(feature = "v8")]
rt::forward!(Operator1<FieldAccess> as ConstructWithOpcode<FieldAccess>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: FieldAccess) = <Operator1<FieldAccess>>::construct_field_access);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ForInParameters> as ConstructWithOpcode<ForInParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ForInParameters) = <Operator1<ForInParameters>>::construct_for_in_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ForOfNextParameters> as ConstructWithOpcode<ForOfNextParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ForOfNextParameters) = <Operator1<ForOfNextParameters>>::construct_for_of_next_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<FrameStateInfo> as ConstructWithOpcode<FrameStateInfo>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: FrameStateInfo) = <Operator1<FrameStateInfo>>::construct_frame_state_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<GetIteratorParameters> as ConstructWithOpcode<GetIteratorParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: GetIteratorParameters) = <Operator1<GetIteratorParameters>>::construct_get_iterator_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<GetTemplateObjectParameters> as ConstructWithOpcode<GetTemplateObjectParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: GetTemplateObjectParameters) = <Operator1<GetTemplateObjectParameters>>::construct_get_template_object_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<GrowFastElementsParameters> as ConstructWithOpcode<GrowFastElementsParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: GrowFastElementsParameters) = <Operator1<GrowFastElementsParameters>>::construct_grow_fast_elements_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<IfValueParameters> as ConstructWithOpcode<IfValueParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: IfValueParameters) = <Operator1<IfValueParameters>>::construct_if_value_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<JSWasmCallParameters> as ConstructWithOpcode<JSWasmCallParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: JSWasmCallParameters) = <Operator1<JSWasmCallParameters>>::construct_js_wasm_call_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<LoadDictionaryFieldParameters> as ConstructWithOpcode<LoadDictionaryFieldParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: LoadDictionaryFieldParameters) = <Operator1<LoadDictionaryFieldParameters>>::construct_load_dictionary_field_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<LoadGlobalParameters> as ConstructWithOpcode<LoadGlobalParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: LoadGlobalParameters) = <Operator1<LoadGlobalParameters>>::construct_load_global_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<LoadLaneParameters> as ConstructWithOpcode<LoadLaneParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: LoadLaneParameters) = <Operator1<LoadLaneParameters>>::construct_load_lane_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<NamedAccess> as ConstructWithOpcode<NamedAccess>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: NamedAccess) = <Operator1<NamedAccess>>::construct_named_access);
#[cfg(feature = "v8")]
rt::forward!(Operator1<NewArgumentsElementsParameters> as ConstructWithOpcode<NewArgumentsElementsParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: NewArgumentsElementsParameters) = <Operator1<NewArgumentsElementsParameters>>::construct_new_arguments_elements_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<NumberOperationParameters> as ConstructWithOpcode<NumberOperationParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: NumberOperationParameters) = <Operator1<NumberOperationParameters>>::construct_number_operation_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ObjectAccess> as ConstructWithOpcode<ObjectAccess>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ObjectAccess) = <Operator1<ObjectAccess>>::construct_object_access);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ObjectStateInfo> as ConstructWithOpcode<ObjectStateInfo>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ObjectStateInfo) = <Operator1<ObjectStateInfo>>::construct_object_state_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ParameterInfo> as ConstructWithOpcode<ParameterInfo>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ParameterInfo) = <Operator1<ParameterInfo>>::construct_parameter_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<PropertyAccess> as ConstructWithOpcode<PropertyAccess>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: PropertyAccess) = <Operator1<PropertyAccess>>::construct_property_access);
#[cfg(feature = "v8")]
rt::forward!(Operator1<RelocatablePtrConstantInfo> as ConstructWithOpcode<RelocatablePtrConstantInfo>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: RelocatablePtrConstantInfo) = <Operator1<RelocatablePtrConstantInfo>>::construct_relocatable_ptr_constant_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<SLVerifierHintParameters> as ConstructWithOpcode<SLVerifierHintParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: SLVerifierHintParameters) = <Operator1<SLVerifierHintParameters>>::construct_sl_verifier_hint_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<ScopeInfoRef> as ConstructWithOpcode<ScopeInfoRef>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: ScopeInfoRef) = <Operator1<ScopeInfoRef>>::construct_scope_info_ref);
#[cfg(feature = "v8")]
rt::forward!(Operator1<SelectParameters> as ConstructWithOpcode<SelectParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: SelectParameters) = <Operator1<SelectParameters>>::construct_select_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<SetPrototypePropertiesParameters> as ConstructWithOpcode<SetPrototypePropertiesParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: SetPrototypePropertiesParameters) = <Operator1<SetPrototypePropertiesParameters>>::construct_set_prototype_properties_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<SharedFunctionInfoRef> as ConstructWithOpcode<SharedFunctionInfoRef>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: SharedFunctionInfoRef) = <Operator1<SharedFunctionInfoRef>>::construct_shared_function_info_ref);
#[cfg(feature = "v8")]
rt::forward!(Operator1<S128ImmediateParameter> as ConstructWithOpcode<S128ImmediateParameter>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: S128ImmediateParameter) = <Operator1<S128ImmediateParameter>>::construct_s128_immediate_parameter);
#[cfg(feature = "v8")]
rt::forward!(Operator1<SparseInputMask> as ConstructWithOpcode<SparseInputMask>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: SparseInputMask) = <Operator1<SparseInputMask>>::construct_sparse_input_mask);
#[cfg(feature = "v8")]
rt::forward!(Operator1<SpeculativeBigIntAsNParameters> as ConstructWithOpcode<SpeculativeBigIntAsNParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: SpeculativeBigIntAsNParameters) = <Operator1<SpeculativeBigIntAsNParameters>>::construct_speculative_bigint_as_n_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<StackCheckKind> as ConstructWithOpcode<StackCheckKind>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: StackCheckKind) = <Operator1<StackCheckKind>>::construct_stack_check_kind);
#[cfg(feature = "v8")]
rt::forward!(Operator1<StoreGlobalParameters> as ConstructWithOpcode<StoreGlobalParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: StoreGlobalParameters) = <Operator1<StoreGlobalParameters>>::construct_store_global_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<StoreLaneParameters> as ConstructWithOpcode<StoreLaneParameters>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: StoreLaneParameters) = <Operator1<StoreLaneParameters>>::construct_store_lane_parameters);
#[cfg(feature = "v8")]
rt::forward!(Operator1<Type> as ConstructWithOpcode<Type>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: Type) = <Operator1<Type>>::construct_type);
#[cfg(feature = "v8")]
rt::forward!(Operator1<TypedObjectStateInfo> as ConstructWithOpcode<TypedObjectStateInfo>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: TypedObjectStateInfo) = <Operator1<TypedObjectStateInfo>>::construct_typed_object_state_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<TypedStateValueInfo> as ConstructWithOpcode<TypedStateValueInfo>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: TypedStateValueInfo) = <Operator1<TypedStateValueInfo>>::construct_typed_state_value_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<UseInfo> as ConstructWithOpcode<UseInfo>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: UseInfo) = <Operator1<UseInfo>>::construct_use_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<WasmElementInfo> as ConstructWithOpcode<WasmElementInfo>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: WasmElementInfo) = <Operator1<WasmElementInfo>>::construct_wasm_element_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<WasmFieldInfo> as ConstructWithOpcode<WasmFieldInfo>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: WasmFieldInfo) = <Operator1<WasmFieldInfo>>::construct_wasm_field_info);
#[cfg(feature = "v8")]
rt::forward!(Operator1<WasmTypeCheckConfig> as ConstructWithOpcode<WasmTypeCheckConfig>: construct(this: *mut Self, opcode: u16, properties: Flags<OperatorProperty, u8>, mnemonic: *const i8, value_in: usize, effect_in: usize, control_in: usize, value_out: usize, effect_out: usize, control_out: usize, parameter: WasmTypeCheckConfig) = <Operator1<WasmTypeCheckConfig>>::construct_wasm_type_check_config);

pub trait PrintOpcode<T>: Sized {
    unsafe fn print_opcode(os: *mut ostream, opcode: T) -> *mut ostream;
}

/// Helper to extract parameters from Operator1<*> operator.
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn op_parameter<T: Copy, U: Copy, V: Copy>(op: *const Operator) -> *const T {
    Operator1::<T, U, V>::parameter(Operator1::<T, U, V>::cast(op))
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
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHashHandle<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "v8")]
impl Operator {
    /// Constructor.
    pub unsafe fn construct(
        this: *mut Self,
        opcode: u16,
        properties: Flags<OperatorProperty, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
    ) {
        (*this).vptr = rt::table!(OPERATOR_VTABLE);
        (*this).mnemonic = mnemonic;
        (*this).opcode = opcode;
        (*this).properties = properties;
        (*this).effect_out = check_range_u8(effect_out);
        (*this).value_in = check_range_u32(value_in);
        (*this).effect_in = check_range_u32(effect_in);
        (*this).control_in = check_range_u32(control_in);
        (*this).value_out = check_range_u32(value_out);
        (*this).control_out = check_range_u32(control_out);
    }
}

#[cfg(feature = "v8")]
pub unsafe fn print_operator(os: *mut ostream, op: *const Operator) -> *mut ostream {
    Operator::print_to(op, os, PrintVerbosity::Verbose);
    os
}

#[cfg(feature = "v8")]
impl Operator {
    pub unsafe fn print_to_impl(this: *const Self, os: *mut ostream, verbose: PrintVerbosity) {
        print_str(os, Self::mnemonic(this));
    }

    pub unsafe fn print_props_to(this: *const Self, os: *mut ostream) {
        rt::scoped!(string, separator = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>)));
        if Self::has_property(this, OperatorProperty::Commutative) {
            print_string(os, &raw const separator);
            print_str(os, c"Commutative".as_ptr());
            string::assign_str_2(&raw mut separator, c", ".as_ptr());
        }
        if Self::has_property(this, OperatorProperty::Associative) {
            print_string(os, &raw const separator);
            print_str(os, c"Associative".as_ptr());
            string::assign_str_2(&raw mut separator, c", ".as_ptr());
        }
        if Self::has_property(this, OperatorProperty::Idempotent) {
            print_string(os, &raw const separator);
            print_str(os, c"Idempotent".as_ptr());
            string::assign_str_2(&raw mut separator, c", ".as_ptr());
        }
        if Self::has_property(this, OperatorProperty::NoRead) {
            print_string(os, &raw const separator);
            print_str(os, c"NoRead".as_ptr());
            string::assign_str_2(&raw mut separator, c", ".as_ptr());
        }
        if Self::has_property(this, OperatorProperty::NoWrite) {
            print_string(os, &raw const separator);
            print_str(os, c"NoWrite".as_ptr());
            string::assign_str_2(&raw mut separator, c", ".as_ptr());
        }
        if Self::has_property(this, OperatorProperty::NoThrow) {
            print_string(os, &raw const separator);
            print_str(os, c"NoThrow".as_ptr());
            string::assign_str_2(&raw mut separator, c", ".as_ptr());
        }
        if Self::has_property(this, OperatorProperty::NoDeopt) {
            print_string(os, &raw const separator);
            print_str(os, c"NoDeopt".as_ptr());
            string::assign_str_2(&raw mut separator, c", ".as_ptr());
        }
    }
}
