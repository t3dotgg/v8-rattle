// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/operator.cc, src/compiler/operator.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__memory::allocator::allocator;
use crate::lib::string::basic_string;
use crate::src::base::flags::{Flags, base_op_and_T_T_da37f, base_op_or_T_T_62dcf};
use crate::src::base::hashing::{bit_equal_to_f32, bit_equal_to_f64, bit_hash_f32, bit_hash_f64, hash};
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, op_shl_MachineRepresentation};
use crate::src::common::globals::{
    BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType, SilenceNanMode, kMaxInt,
    op_shl_ConvertReceiverMode, op_shl_CreateArgumentsType, op_shl_SilenceNanMode,
};
use crate::src::compiler::common_operator::{
    AssertParameters, BranchParameters, DeoptimizeParameters, ExitMachineGraphParameters, IfValueParameters,
    LoadTrustedPointerParameters, ObjectStateInfo, ParameterInfo, RegionObservability, RelocatablePtrConstantInfo,
    SLVerifierHintParameters, SelectParameters, SparseInputMask, TrapId, TypedObjectStateInfo, TypedStateValueInfo,
    op_shl_AssertParameters_ref, op_shl_BranchHint, op_shl_BranchParameters_ref, op_shl_DeoptimizeParameters,
    op_shl_ExitMachineGraphParameters_ref, op_shl_IfValueParameters_ref, op_shl_LoadTrustedPointerParameters,
    op_shl_ObjectStateInfo_ref, op_shl_ParameterInfo_ref, op_shl_RegionObservability,
    op_shl_RelocatablePtrConstantInfo_ref, op_shl_SLVerifierHintParameters_ref, op_shl_SelectParameters_ref,
    op_shl_SparseInputMask_ref, op_shl_TypedObjectStateInfo_ref, op_shl_TypedStateValueInfo_ref,
};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateInfo, op_shl_FrameStateInfo_ref};
use crate::src::compiler::globals::{CheckForMinusZeroMode, StackCheckKind, op_shl_CheckForMinusZeroMode};
use crate::src::compiler::heap_refs::{MapRef, ScopeInfoRef, SharedFunctionInfoRef};
use crate::src::compiler::js_operator::{
    CallForwardVarargsParameters, CallParameters, CallRuntimeParameters, CloneObjectParameters,
    ConstructForwardVarargsParameters, ConstructParameters, ContextAccess, CreateArrayIteratorParameters,
    CreateArrayParameters, CreateBoundFunctionParameters, CreateCollectionIteratorParameters,
    CreateFunctionContextParameters, CreateGeneratorObjectParameters, CreateLiteralParameters,
    DefineNamedOwnPropertyParameters, EmbeddedHintParameter, FeedbackParameter, ForInParameters, ForOfNextParameters,
    GetIteratorParameters, GetTemplateObjectParameters, JSWasmCallParameters, LoadGlobalParameters, NamedAccess,
    PropertyAccess, SetPrototypePropertiesParameters, StoreGlobalParameters, ToObjectMode,
    op_shl_CallForwardVarargsParameters_ref, op_shl_CallParameters_ref, op_shl_CallRuntimeParameters_ref,
    op_shl_CloneObjectParameters_ref, op_shl_ConstructForwardVarargsParameters_ref, op_shl_ConstructParameters_ref,
    op_shl_ContextAccess_ref, op_shl_CreateArrayIteratorParameters_ref, op_shl_CreateArrayParameters_ref,
    op_shl_CreateBoundFunctionParameters_ref, op_shl_CreateCollectionIteratorParameters_ref,
    op_shl_CreateFunctionContextParameters_ref, op_shl_CreateGeneratorObjectParameters_ref,
    op_shl_CreateLiteralParameters_ref, op_shl_DefineNamedOwnPropertyParameters_ref, op_shl_EmbeddedHintParameter_ref,
    op_shl_FeedbackParameter_ref, op_shl_ForInParameters_ref, op_shl_ForOfNextParameters_ref,
    op_shl_GetIteratorParameters_ref, op_shl_GetTemplateObjectParameters_ref, op_shl_JSWasmCallParameters_ref,
    op_shl_LoadGlobalParameters_ref, op_shl_NamedAccess_ref, op_shl_PropertyAccess_ref,
    op_shl_SetPrototypePropertiesParameters_ref, op_shl_StoreGlobalParameters_ref, op_shl_ToObjectMode,
};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{
    AtomicLoadParameters, AtomicOpParameters, AtomicStoreParameters, LoadLaneParameters, LoadTransformParameters,
    S128ImmediateParameter, ShiftKind, StackSlotRepresentation, StoreLaneParameters, StorePairRepresentation,
    StoreRepresentation, TruncateKind, op_shl_16, op_shl_AtomicLoadParameters, op_shl_AtomicOpParameters,
    op_shl_AtomicStoreParameters, op_shl_LoadLaneParameters, op_shl_LoadTransformParameters,
    op_shl_StackSlotRepresentation, op_shl_StoreLaneParameters, op_shl_StorePairRepresentation,
    op_shl_StoreRepresentation, op_shl_TruncateKind,
};
use crate::src::compiler::simplified_operator::{
    AllocateParameters, AssertNotNullParameters, BigIntOperationHint, BigIntOperationParameters, CheckBoundsParameters,
    CheckFloat64HoleParameters, CheckHomomorphicParameters, CheckIfParameters, CheckMapsParameters,
    CheckMinusZeroParameters, CheckParameters, CheckTaggedInputParameters, ElementAccess, ElementsTransition,
    ElementsTransitionWithMultipleSources, FastApiCallParameters, FieldAccess, GrowFastElementsParameters,
    LoadDictionaryFieldParameters, NewArgumentsElementsParameters, NumberOperationHint, NumberOperationParameters,
    ObjectAccess, SpeculativeBigIntAsNParameters, TransitionAndStoreElementParameters,
    TransitionAndStoreNonNumberElementParameters, TransitionAndStoreNumberElementParameters, WasmElementInfo,
    WasmFieldInfo, op_shl_AllocateParameters, op_shl_AssertNotNullParameters_ref, op_shl_BigIntOperationHint,
    op_shl_BigIntOperationParameters_ref, op_shl_CheckBoundsParameters_ref, op_shl_CheckFloat64HoleParameters_ref,
    op_shl_CheckHomomorphicParameters_ref, op_shl_CheckIfParameters_ref, op_shl_CheckMapsParameters_ref,
    op_shl_CheckMinusZeroParameters_ref, op_shl_CheckParameters_ref, op_shl_CheckTaggedInputParameters_ref,
    op_shl_ElementAccess_ref, op_shl_ElementsTransition, op_shl_ElementsTransitionWithMultipleSources,
    op_shl_FastApiCallParameters_ref, op_shl_GrowFastElementsParameters_ref, op_shl_LoadDictionaryFieldParameters_ref,
    op_shl_NewArgumentsElementsParameters_ref, op_shl_NumberOperationHint, op_shl_NumberOperationParameters_ref,
    op_shl_ObjectAccess_ref, op_shl_SpeculativeBigIntAsNParameters_ref, op_shl_TransitionAndStoreElementParameters,
    op_shl_TransitionAndStoreNonNumberElementParameters, op_shl_TransitionAndStoreNumberElementParameters,
    op_shl_WasmElementInfo_ref, op_shl_WasmFieldInfo_ref,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::wasm_compiler_definitions::{WasmTypeCheckConfig, op_shl_WasmTypeCheckConfig_ref};
use crate::src::copies::base::hashing::hash_combine_u16_usize;
use crate::src::handles::handles::{Handle, Handle_equal_to, Handle_hash, op_shl_HeapObject};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::{Float64, op_shl_Float64_ref};
use crate::src::wasm::struct_types::ArrayType;
use crate::src::wasm::value_type::{ValueType, op_shl_ValueType};
use crate::src::zone::zone::ZoneObject;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, op_shl_MapRef};

#[inline(always)]
pub unsafe fn CheckRange_u8(val: usize) -> u8 {
    // The getters on Operator for input and output counts currently return int.
    // Thus check that the given value fits in the integer range.
    // TODO(titzer): Remove this check once the getters return size_t.
    let _cmp = CmpLEImpl_usize_usize(val, (u8::MAX as usize).min(kMaxInt as usize));
    rt::check!(
        _cmp,
        V8_Fatal,
        c"val <= std::min(static_cast<size_t>(std::numeric_limits<N>::max()), static_cast<size_t>(kMaxInt))"
    );
    val as u8
}

#[inline(always)]
pub unsafe fn CheckRange_u32(val: usize) -> u32 {
    // The getters on Operator for input and output counts currently return int.
    // Thus check that the given value fits in the integer range.
    // TODO(titzer): Remove this check once the getters return size_t.
    let _cmp = CmpLEImpl_usize_usize(val, (u32::MAX as usize).min(kMaxInt as usize));
    rt::check!(
        _cmp,
        V8_Fatal,
        c"val <= std::min(static_cast<size_t>(std::numeric_limits<N>::max()), static_cast<size_t>(kMaxInt))"
    );
    val as u32
}

impl Operator {
    /// Constructor.
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
    ) {
        (*this).vptr = &raw const Operator_VTABLE.0.0.slots as *const rt::Table;
        (*this).mnemonic_ = mnemonic;
        (*this).opcode_ = opcode;
        (*this).properties_ = properties;
        (*this).effect_out_ = CheckRange_u8(effect_out);
        (*this).value_in_ = CheckRange_u32(value_in);
        (*this).effect_in_ = CheckRange_u32(effect_in);
        (*this).control_in_ = CheckRange_u32(control_in);
        (*this).value_out_ = CheckRange_u32(value_out);
        (*this).control_out_ = CheckRange_u32(control_out);
    }
}

pub unsafe fn op_shl(os: *mut ostream, op: *const Operator) -> *mut ostream {
    Operator::PrintTo(op, os, operator_print_verbosity::kVerbose);
    os
}

impl Operator {
    pub unsafe fn PrintToImpl(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(os, Self::mnemonic(this));
    }

    pub unsafe fn PrintPropsTo(this: *const Self, os: *mut ostream) {
        rt::local!(separator, basic_string<i8>);
        <basic_string<i8>>::ctor_0(separator, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        let _separator = rt::guard(separator);
        if Self::HasProperty(this, Self::kCommutative) {
            op_shl_i8_char_traits_i8_allocator_i8(os, separator);
            op_shl_char_traits_i8_i8_ptr(os, c"Commutative".as_ptr());
            <basic_string<i8>>::op_assign_i8_ptr(separator, c", ".as_ptr());
        }
        if Self::HasProperty(this, Self::kAssociative) {
            op_shl_i8_char_traits_i8_allocator_i8(os, separator);
            op_shl_char_traits_i8_i8_ptr(os, c"Associative".as_ptr());
            <basic_string<i8>>::op_assign_i8_ptr(separator, c", ".as_ptr());
        }
        if Self::HasProperty(this, Self::kIdempotent) {
            op_shl_i8_char_traits_i8_allocator_i8(os, separator);
            op_shl_char_traits_i8_i8_ptr(os, c"Idempotent".as_ptr());
            <basic_string<i8>>::op_assign_i8_ptr(separator, c", ".as_ptr());
        }
        if Self::HasProperty(this, Self::kNoRead) {
            op_shl_i8_char_traits_i8_allocator_i8(os, separator);
            op_shl_char_traits_i8_i8_ptr(os, c"NoRead".as_ptr());
            <basic_string<i8>>::op_assign_i8_ptr(separator, c", ".as_ptr());
        }
        if Self::HasProperty(this, Self::kNoWrite) {
            op_shl_i8_char_traits_i8_allocator_i8(os, separator);
            op_shl_char_traits_i8_i8_ptr(os, c"NoWrite".as_ptr());
            <basic_string<i8>>::op_assign_i8_ptr(separator, c", ".as_ptr());
        }
        if Self::HasProperty(this, Self::kNoThrow) {
            op_shl_i8_char_traits_i8_allocator_i8(os, separator);
            op_shl_char_traits_i8_i8_ptr(os, c"NoThrow".as_ptr());
            <basic_string<i8>>::op_assign_i8_ptr(separator, c", ".as_ptr());
        }
        if Self::HasProperty(this, Self::kNoDeopt) {
            op_shl_i8_char_traits_i8_allocator_i8(os, separator);
            op_shl_char_traits_i8_i8_ptr(os, c"NoDeopt".as_ptr());
            <basic_string<i8>>::op_assign_i8_ptr(separator, c", ".as_ptr());
        }
    }
}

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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator_vtable {
    pub destroy: unsafe fn(*mut Operator),
    pub delete: unsafe fn(*mut Operator),
    pub Equals: unsafe fn(*const Operator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator, *mut ostream, Operator_PrintVerbosity),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator {
    pub vptr: *const rt::Table,
    pub mnemonic_: *const i8,
    pub opcode_: u16,
    pub properties_: Flags<u8>,
    /// Stored out of order for better field packing.
    pub effect_out_: u8,
    pub value_in_: u32,
    pub effect_in_: u32,
    pub control_in_: u32,
    pub value_out_: u32,
    pub control_out_: u32,
}

pub static Operator_VTABLE: rt::Const<(rt::VTable<Operator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator_vtable {
        destroy: Operator::dtor,
        delete: |p0| unsafe {
            Operator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator>());
        },
        Equals: Operator::Equals,
        HashCode: Operator::HashCode,
        PrintToImpl: Operator::PrintToImpl,
    },
},));

/// Properties inform the operator-independent optimizer about legal
/// transformations for nodes that have this operator.
pub type Operator_Property = u8;
impl Operator {
    pub const kNoProperties: Operator_Property = 0;
    /// OP(a, b) == OP(b, a) for all inputs.
    pub const kCommutative: Operator_Property = 1 << 0;
    /// OP(a, OP(b,c)) == OP(OP(a,b), c) for all inputs.
    pub const kAssociative: Operator_Property = 1 << 1;
    /// OP(a); OP(a) == OP(a).
    pub const kIdempotent: Operator_Property = 1 << 2;
    /// Has no scheduling dependency on Effects
    pub const kNoRead: Operator_Property = 1 << 3;
    /// Does not modify any Effects and thereby
    /// create new scheduling dependencies.
    pub const kNoWrite: Operator_Property = 1 << 4;
    /// Can never generate an exception.
    pub const kNoThrow: Operator_Property = 1 << 5;
    /// Can never generate an eager deoptimization exit.
    pub const kNoDeopt: Operator_Property = 1 << 6;
    pub const kFoldable: Operator_Property = Self::kNoRead | Self::kNoWrite;
    pub const kEliminatable: Operator_Property = Self::kNoDeopt | Self::kNoWrite | Self::kNoThrow;
    pub const kKontrol: Operator_Property = Self::kNoDeopt | Self::kFoldable | Self::kNoThrow;
    pub const kPure: Operator_Property = Self::kKontrol | Self::kIdempotent;
}

pub type Operator_PrintVerbosity = i32;
pub mod operator_print_verbosity {
    pub const kVerbose: i32 = 0;
    pub const kSilent: i32 = 1;
}

impl Operator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// A small integer unique to all instances of a particular kind of operator,
    /// useful for quick matching for specific kinds of operators. For fast access
    /// the opcode is stored directly in the operator object.
    #[inline]
    pub unsafe fn opcode(this: *const Self) -> u16 { (*this).opcode_ }

    /// Returns a constant string representing the mnemonic of the operator,
    /// without the static parameters. Useful for debugging.
    #[inline]
    pub unsafe fn mnemonic(this: *const Self) -> *const i8 { (*this).mnemonic_ }

    /// Check if this operator equals another operator. Equivalent operators can
    /// be merged, and nodes with equivalent operators and equivalent inputs
    /// can be merged.
    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const Self) -> bool { Self::opcode(this) == Self::opcode(that) }

    /// Compute a hashcode to speed up equivalence-set checking.
    /// Equal operators should always have equal hashcodes, and unequal operators
    /// should have unequal hashcodes with high probability.
    #[inline]
    pub unsafe fn HashCode(this: *const Self) -> usize { rt::zeroed!(hash<u16>).call_u16_ref(Self::opcode(this)) }

    /// Check whether this operator has the given property.
    #[inline]
    pub unsafe fn HasProperty(this: *const Self, property: Operator_Property) -> bool {
        base_op_and_T_T_da37f(Self::properties(this), property).base_op_eq_T_const_847c7(property)
    }

    #[inline]
    pub unsafe fn properties(this: *const Self) -> Flags<u8> { (*this).properties_ }

    /// TODO(titzer): convert return values here to size_t.
    #[inline]
    pub unsafe fn ValueInputCount(this: *const Self) -> i32 { (*this).value_in_ as i32 }

    #[inline]
    pub unsafe fn EffectInputCount(this: *const Self) -> i32 { (*this).effect_in_ as i32 }

    #[inline]
    pub unsafe fn ControlInputCount(this: *const Self) -> i32 { (*this).control_in_ as i32 }

    #[inline]
    pub unsafe fn ValueOutputCount(this: *const Self) -> i32 { (*this).value_out_ as i32 }

    #[inline]
    pub unsafe fn EffectOutputCount(this: *const Self) -> i32 { (*this).effect_out_ as i32 }

    #[inline]
    pub unsafe fn ControlOutputCount(this: *const Self) -> i32 { (*this).control_out_ as i32 }

    #[inline]
    pub unsafe fn ZeroIfEliminatable(properties: Flags<u8>) -> usize {
        (if base_op_and_T_T_da37f(properties, Self::kEliminatable).base_op_eq_T_const_847c7(Self::kEliminatable) {
            0i32
        } else {
            1i32
        }) as usize
    }

    #[inline]
    pub unsafe fn ZeroIfNoThrow(properties: Flags<u8>) -> usize {
        (if base_op_and_T_T_da37f(properties, Self::kNoThrow).base_op_eq_T_const_847c7(Self::kNoThrow) {
            0i32
        } else {
            2i32
        }) as usize
    }

    #[inline]
    pub unsafe fn ZeroIfPure(properties: Flags<u8>) -> usize {
        (if base_op_and_T_T_da37f(properties, Self::kPure).base_op_eq_T_const_847c7(Self::kPure) { 0i32 } else { 1i32 })
            as usize
    }

    // TODO(titzer): API for input and output types, for typechecking graph.

    /// Print the full operator into the given stream, including any
    /// static parameters. Useful for debugging and visualizing the IR.
    #[inline]
    pub unsafe fn PrintTo(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        // We cannot make PrintTo virtual, because default arguments to virtual
        // methods are banned in the style guide.
        ((**(this as *const *const Operator_vtable)).PrintToImpl)(this, os, verbose);
    }
}

#[inline]
pub unsafe fn op_or(lhs: Operator_Property, rhs: Operator_Property) -> Flags<u8> {
    base_op_or_T_T_62dcf(<Flags<u8>>::base_new_T_a7beb(lhs), rhs)
}

/// Default equality function for below Operator1<*> class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct compiler_OpEqualTo_686cf<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

/// Default hashing function for below Operator1<*> class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct compiler_OpHash_b52b5<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

/// A templatized implementation of Operator that has one static parameter of
/// type {T} with the proper default equality and hashing functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1<T, Pred = compiler_OpEqualTo_686cf<T>, Hash = compiler_OpHash_b52b5<T>> {
    pub base: Operator,
    pub parameter_: T,
    pub _of: std::marker::PhantomData<(Pred, Hash)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operator1_vtable<T, Pred = compiler_OpEqualTo_686cf<T>, Hash = compiler_OpHash_b52b5<T>> {
    pub destroy: unsafe fn(*mut Operator1<T, Pred, Hash>),
    pub delete: unsafe fn(*mut Operator1<T, Pred, Hash>),
    pub Equals: unsafe fn(*const Operator1<T, Pred, Hash>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const Operator1<T, Pred, Hash>) -> usize,
    pub PrintToImpl: unsafe fn(*const Operator1<T, Pred, Hash>, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const Operator1<T, Pred, Hash>, *mut ostream, Operator_PrintVerbosity),
    pub _of: std::marker::PhantomData<(Pred, Hash)>,
}

pub static Operator1_bool_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<bool>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<bool, compiler_OpEqualTo_686cf<bool>, compiler_OpHash_b52b5<bool>> {
        destroy: <Operator1<bool>>::compiler_dtor_73d33,
        delete: |p0| unsafe {
            <Operator1<bool>>::compiler_dtor_73d33(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<bool>>());
        },
        Equals: <Operator1<bool>>::compiler_Equals_Operator_ptr_const_4437c,
        HashCode: <Operator1<bool>>::compiler_HashCode_const_5f565,
        PrintToImpl: <Operator1<bool>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_cccfd,
        PrintParameter: <Operator1<bool>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_e7bac,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<bool> {
    #[inline]
    pub unsafe fn compiler_dtor_73d33(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_bool(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: bool,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_bool_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_4437c(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<bool> { _empty: 0, _of: std::marker::PhantomData }
            .call_bool_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_5f565(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<bool> { _empty: 0, _of: std::marker::PhantomData }.call_bool_ref(*Self::parameter(this)),
        )
    }

    // For most parameter types, we have only a verbose way to print them, namely
    // ostream << parameter. But for some types it is particularly useful to have
    // a shorter way to print them for the node labels in Turbolizer. The
    // following method can be overridden to provide a concise and a verbose
    // printing of a parameter.

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_e7bac(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_bool(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_cccfd(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_e7bac(this, os, verbose);
    }
}

pub static Operator1_const_i8_ptr_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<*const i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<*const i8, compiler_OpEqualTo_686cf<*const i8>, compiler_OpHash_b52b5<*const i8>> {
            destroy: <Operator1<*const i8>>::compiler_dtor_ba015,
            delete: |p0| unsafe {
                <Operator1<*const i8>>::compiler_dtor_ba015(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<*const i8>>());
            },
            Equals: <Operator1<*const i8>>::compiler_Equals_Operator_ptr_const_18bbe,
            HashCode: <Operator1<*const i8>>::compiler_HashCode_const_8d5f2,
            PrintToImpl: <Operator1<*const i8>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_bc99b,
            PrintParameter: <Operator1<*const i8>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_8c594,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<*const i8> {
    #[inline]
    pub unsafe fn compiler_dtor_ba015(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_i8_ptr(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: *const i8,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_const_i8_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_18bbe(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<*const i8> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_1419d(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_8d5f2(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<*const i8> { _empty: 0, _of: std::marker::PhantomData }
                .base_call_T_const_3fd89(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_8c594(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_bc99b(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_8c594(this, os, verbose);
    }
}

pub static Operator1_const_CallDescriptor_ptr_VTABLE: rt::Const<
    (rt::VTable<Operator1_vtable<*const CallDescriptor>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        *const CallDescriptor,
        compiler_OpEqualTo_686cf<*const CallDescriptor>,
        compiler_OpHash_b52b5<*const CallDescriptor>,
    > {
        destroy: <Operator1<*const CallDescriptor>>::compiler_dtor_f22ec,
        delete: |p0| unsafe {
            <Operator1<*const CallDescriptor>>::compiler_dtor_f22ec(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<*const CallDescriptor>>());
        },
        Equals: <Operator1<*const CallDescriptor>>::compiler_Equals_Operator_ptr_const_6e902,
        HashCode: <Operator1<*const CallDescriptor>>::compiler_HashCode_const_ba32d,
        PrintToImpl: <Operator1<*const CallDescriptor>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_c576f,
        PrintParameter:
            <Operator1<*const CallDescriptor>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_b33a2,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<*const CallDescriptor> {
    #[inline]
    pub unsafe fn compiler_dtor_f22ec(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CallDescriptor_ptr(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: *const CallDescriptor,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_const_CallDescriptor_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_6e902(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<*const CallDescriptor> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_1419d(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_ba32d(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<*const CallDescriptor> { _empty: 0, _of: std::marker::PhantomData }
                .base_call_T_const_3fd89(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_b33a2(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this) as *const rt::c_void,
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_c576f(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        ((**(this as *const *const Operator1_vtable<*const CallDescriptor>)).PrintParameter)(this, os, verbose);
    }
}

pub static Operator1_const_ArrayType_ptr_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<*const ArrayType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            *const ArrayType,
            compiler_OpEqualTo_686cf<*const ArrayType>,
            compiler_OpHash_b52b5<*const ArrayType>,
        > {
            destroy: <Operator1<*const ArrayType>>::compiler_dtor_974d6,
            delete: |p0| unsafe {
                <Operator1<*const ArrayType>>::compiler_dtor_974d6(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<*const ArrayType>>());
            },
            Equals: <Operator1<*const ArrayType>>::compiler_Equals_Operator_ptr_const_b7daa,
            HashCode: <Operator1<*const ArrayType>>::compiler_HashCode_const_aca67,
            PrintToImpl: <Operator1<*const ArrayType>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_df29e,
            PrintParameter:
                <Operator1<*const ArrayType>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_32a36,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<*const ArrayType> {
    #[inline]
    pub unsafe fn compiler_dtor_974d6(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ArrayType_ptr(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: *const ArrayType,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_const_ArrayType_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_b7daa(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<*const ArrayType> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_1419d(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_aca67(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<*const ArrayType> { _empty: 0, _of: std::marker::PhantomData }
                .base_call_T_const_3fd89(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_32a36(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this) as *const rt::c_void,
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_df29e(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_32a36(this, os, verbose);
    }
}

pub type Operator1_f64 = Operator1<f64, OpEqualTo_f64, OpHash_f64>;

pub type Operator1_f64_vtable = Operator1_vtable<f64, OpEqualTo_f64, OpHash_f64>;

pub static Operator1_f64_VTABLE: rt::Const<(rt::VTable<Operator1_f64_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_f64_vtable {
        destroy: Operator1_f64::compiler_dtor_ee1cd,
        delete: |p0| unsafe {
            Operator1_f64::compiler_dtor_ee1cd(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_f64>());
        },
        Equals: Operator1_f64::compiler_Equals_Operator_ptr_const_42406,
        HashCode: Operator1_f64::compiler_HashCode_const_1e62b,
        PrintToImpl: Operator1_f64::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_dc66e,
        PrintParameter: Operator1_f64::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_53ab0,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1_f64 {
    #[inline]
    pub unsafe fn compiler_dtor_ee1cd(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_f64(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: f64,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_42406(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        bit_equal_to_f64 { _empty: 0 }.call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_1e62b(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            bit_hash_f64 { _empty: 0 }.call(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_53ab0(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_f64(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_dc66e(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_53ab0(this, os, verbose);
    }
}

pub type Operator1_f32 = Operator1<f32, OpEqualTo_f32, OpHash_f32>;

pub type Operator1_f32_vtable = Operator1_vtable<f32, OpEqualTo_f32, OpHash_f32>;

pub static Operator1_f32_VTABLE: rt::Const<(rt::VTable<Operator1_f32_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_f32_vtable {
        destroy: Operator1_f32::compiler_dtor_5d828,
        delete: |p0| unsafe {
            Operator1_f32::compiler_dtor_5d828(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_f32>());
        },
        Equals: Operator1_f32::compiler_Equals_Operator_ptr_const_e7829,
        HashCode: Operator1_f32::compiler_HashCode_const_1ef70,
        PrintToImpl: Operator1_f32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_4eccf,
        PrintParameter: Operator1_f32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cd643,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1_f32 {
    #[inline]
    pub unsafe fn compiler_dtor_5d828(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: f32,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_f32_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_e7829(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        bit_equal_to_f32 { _empty: 0 }.call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_1ef70(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            bit_hash_f32 { _empty: 0 }.call(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cd643(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_f32(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_4eccf(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cd643(this, os, verbose);
    }
}

pub static Operator1_i32_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>> {
        destroy: <Operator1<i32>>::compiler_dtor_47878,
        delete: |p0| unsafe {
            <Operator1<i32>>::compiler_dtor_47878(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<i32>>());
        },
        Equals: <Operator1<i32>>::compiler_Equals_Operator_ptr_const_e317d,
        HashCode: <Operator1<i32>>::compiler_HashCode_const_ae58a,
        PrintToImpl: <Operator1<i32>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_68d0d,
        PrintParameter: <Operator1<i32>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a42ca,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<i32> {
    #[inline]
    pub unsafe fn compiler_dtor_47878(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_dtor_d12ee(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_dtor_ff704(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_dtor_efe08(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_dtor_c548b(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_i32(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: i32,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn ctor_SilenceNanMode(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SilenceNanMode,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_SilenceNanMode_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn ctor_ShiftKind(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ShiftKind,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ShiftKind_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn ctor_TrapId(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TrapId,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_TrapId_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn ctor_TruncateKind(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TruncateKind,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_TruncateKind_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_e317d(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<i32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d51b9(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_94008(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<i32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d51b9(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_70425(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<i32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d51b9(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_d9169(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<i32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d51b9(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_4e4e2(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<i32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d51b9(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_ae58a(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_i32_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_080cd(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<i32> { _empty: 0, _of: std::marker::PhantomData }.base_call_T_const_c6f27(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_f84bd(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_ShiftKind_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_89b45(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_TrapId_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_ffbd2(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_TruncateKind_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a42ca(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_7d5ae(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_SilenceNanMode(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ddc4e(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::machine_operator::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::common_operator::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ac5a2(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_TruncateKind(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_68d0d(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a42ca(this, os, verbose);
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_4f870(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_7d5ae(this, os, verbose);
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_f575c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ddc4e(this, os, verbose);
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(this, os, verbose);
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_a62ff(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ac5a2(this, os, verbose);
    }
}

pub static Operator1_isize_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<isize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<isize, compiler_OpEqualTo_686cf<isize>, compiler_OpHash_b52b5<isize>> {
        destroy: <Operator1<isize>>::compiler_dtor_0c836,
        delete: |p0| unsafe {
            <Operator1<isize>>::compiler_dtor_0c836(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<isize>>());
        },
        Equals: <Operator1<isize>>::compiler_Equals_Operator_ptr_const_e57df,
        HashCode: <Operator1<isize>>::compiler_HashCode_const_858ed,
        PrintToImpl: <Operator1<isize>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_747d0,
        PrintParameter: <Operator1<isize>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a8754,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<isize> {
    #[inline]
    pub unsafe fn compiler_dtor_0c836(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_isize(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: isize,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_e57df(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<isize> { _empty: 0, _of: std::marker::PhantomData }
            .call_isize_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_858ed(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<isize> { _empty: 0, _of: std::marker::PhantomData }.call_isize_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a8754(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_isize(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_747d0(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a8754(this, os, verbose);
    }
}

pub static Operator1_u32_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<u32, compiler_OpEqualTo_686cf<u32>, compiler_OpHash_b52b5<u32>> {
        destroy: <Operator1<u32>>::compiler_dtor_6eb75,
        delete: |p0| unsafe {
            <Operator1<u32>>::compiler_dtor_6eb75(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<u32>>());
        },
        Equals: <Operator1<u32>>::compiler_Equals_Operator_ptr_const_0eac3,
        HashCode: <Operator1<u32>>::compiler_HashCode_const_878a0,
        PrintToImpl: <Operator1<u32>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_650f3,
        PrintParameter: <Operator1<u32>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_bef4d,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<u32> {
    #[inline]
    pub unsafe fn compiler_dtor_6eb75(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_dtor_edf3c(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_dtor_7377f(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_u32(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: u32,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_u32_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn ctor_ConvertReceiverMode(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ConvertReceiverMode,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ConvertReceiverMode_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn ctor_ExternalArrayType(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ExternalArrayType,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ExternalArrayType_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_0eac3(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<u32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_93df7(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_487a6(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<u32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_93df7(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_ceb3d(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<u32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_93df7(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_878a0(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<u32> { _empty: 0, _of: std::marker::PhantomData }.call_u32_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_099c7(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<u32> { _empty: 0, _of: std::marker::PhantomData }
                .call_ConvertReceiverMode_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_3ac8b(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<u32> { _empty: 0, _of: std::marker::PhantomData }.base_call_T_const_1665f(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_bef4d(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_9b1d5(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ConvertReceiverMode(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_d2b0b(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this) as i32),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_650f3(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_bef4d(this, os, verbose);
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_ddc9f(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_9b1d5(this, os, verbose);
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5a0b3(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_d2b0b(this, os, verbose);
    }
}

pub static Operator1_usize_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<usize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<usize, compiler_OpEqualTo_686cf<usize>, compiler_OpHash_b52b5<usize>> {
        destroy: <Operator1<usize>>::compiler_dtor_4cc6d,
        delete: |p0| unsafe {
            <Operator1<usize>>::compiler_dtor_4cc6d(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<usize>>());
        },
        Equals: <Operator1<usize>>::compiler_Equals_Operator_ptr_const_e1ecd,
        HashCode: <Operator1<usize>>::compiler_HashCode_const_3b9dd,
        PrintToImpl: <Operator1<usize>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_2e270,
        PrintParameter: <Operator1<usize>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_e5168,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<usize> {
    #[inline]
    pub unsafe fn compiler_dtor_4cc6d(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_usize(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: usize,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_usize_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_e1ecd(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<usize> { _empty: 0, _of: std::marker::PhantomData }
            .call_usize_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_3b9dd(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_e5168(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_2e270(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_e5168(this, os, verbose);
    }
}

pub static Operator1_AtomicMemoryOrder_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<u8, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>> {
            destroy: <Operator1<u8>>::compiler_dtor_07bb8,
            delete: |p0| unsafe {
                <Operator1<u8>>::compiler_dtor_07bb8(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<u8>>());
            },
            Equals: <Operator1<u8>>::compiler_Equals_Operator_ptr_const_bac31,
            HashCode: <Operator1<u8>>::compiler_HashCode_const_08816,
            PrintToImpl: <Operator1<u8>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_b97da,
            PrintParameter: <Operator1<u8>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_887b1,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<u8> {
    #[inline]
    pub unsafe fn compiler_dtor_07bb8(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_dtor_5fe0a(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_dtor_de9f1(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_dtor_557ac(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_dtor_9f43a(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_dtor_38900(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_dtor_f5b85(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_dtor_39efe(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_dtor_4d66d(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_dtor_60ed3(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_dtor_a54f9(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_AtomicMemoryOrder(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AtomicMemoryOrder,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_AtomicMemoryOrder_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn ctor_BranchHint(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: BranchHint,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_BranchHint_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn ctor_CreateArgumentsType(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateArgumentsType,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CreateArgumentsType_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn ctor_ElementsKind(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ElementsKind,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ElementsKind_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn ctor_MachineRepresentation(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: MachineRepresentation,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_MachineRepresentation_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn ctor_BigIntOperationHint(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: BigIntOperationHint,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_BigIntOperationHint_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn ctor_CheckForMinusZeroMode(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckForMinusZeroMode,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckForMinusZeroMode_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn ctor_NumberOperationHint(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: NumberOperationHint,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_NumberOperationHint_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn ctor_RegionObservability(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: RegionObservability,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_RegionObservability_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn ctor_StackCheckKind(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: StackCheckKind,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_StackCheckKind_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn ctor_ToObjectMode(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ToObjectMode,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ToObjectMode_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_bac31(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d76db(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_b2f6d(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d76db(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_51fc9(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d76db(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_0021d(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d76db(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_83e0d(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d76db(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_f4236(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d76db(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_dfb44(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d76db(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_4d789(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d76db(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_846f2(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d76db(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_8f6aa(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d76db(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_ed5d3(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_d76db(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_08816(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_AtomicMemoryOrder_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_f0770(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.base_call_T_const_ca4b5(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_78595(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<u8> { _empty: 0, _of: std::marker::PhantomData }
                .call_CreateArgumentsType_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_5323d(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.base_call_T_const_ca4b5(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_7c438(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<u8> { _empty: 0, _of: std::marker::PhantomData }
                .call_MachineRepresentation_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_e5821(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<u8> { _empty: 0, _of: std::marker::PhantomData }
                .call_BigIntOperationHint_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_e070c(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<u8> { _empty: 0, _of: std::marker::PhantomData }
                .call_CheckForMinusZeroMode_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_71316(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<u8> { _empty: 0, _of: std::marker::PhantomData }
                .call_NumberOperationHint_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_cc3f2(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<u8> { _empty: 0, _of: std::marker::PhantomData }
                .call_RegionObservability_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_b583f(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_StackCheckKind_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_7fc80(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_ToObjectMode_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_887b1(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::codegen::atomic_memory_order::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_344c5(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_BranchHint(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_31dea(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CreateArgumentsType(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a8d6d(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::objects::elements_kind::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0513e(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_MachineRepresentation(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_27d2f(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_BigIntOperationHint(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_21952(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckForMinusZeroMode(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_4d8bf(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_NumberOperationHint(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_4f34a(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_RegionObservability(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_d9782(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::globals::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_f3049(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ToObjectMode(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_b97da(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_887b1(this, os, verbose);
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5da5a(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_344c5(this, os, verbose);
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_ab87c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_31dea(this, os, verbose);
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_9aa4e(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a8d6d(this, os, verbose);
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d31dd(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0513e(this, os, verbose);
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_3333b(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_27d2f(this, os, verbose);
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e523d(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_21952(this, os, verbose);
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d9279(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_4d8bf(this, os, verbose);
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_99749(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_4f34a(this, os, verbose);
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_cab96(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_d9782(this, os, verbose);
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_82357(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_f3049(this, os, verbose);
    }
}

pub static Operator1_BranchHint_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<u8, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>> {
        destroy: <Operator1<u8>>::compiler_dtor_5fe0a,
        delete: |p0| unsafe {
            <Operator1<u8>>::compiler_dtor_5fe0a(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<u8>>());
        },
        Equals: <Operator1<u8>>::compiler_Equals_Operator_ptr_const_b2f6d,
        HashCode: <Operator1<u8>>::compiler_HashCode_const_f0770,
        PrintToImpl: <Operator1<u8>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5da5a,
        PrintParameter: <Operator1<u8>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_344c5,
        _of: std::marker::PhantomData,
    },
},));

pub static Operator1_ConvertReceiverMode_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<u32, compiler_OpEqualTo_686cf<u32>, compiler_OpHash_b52b5<u32>> {
            destroy: <Operator1<u32>>::compiler_dtor_edf3c,
            delete: |p0| unsafe {
                <Operator1<u32>>::compiler_dtor_edf3c(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<u32>>());
            },
            Equals: <Operator1<u32>>::compiler_Equals_Operator_ptr_const_487a6,
            HashCode: <Operator1<u32>>::compiler_HashCode_const_099c7,
            PrintToImpl: <Operator1<u32>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_ddc9f,
            PrintParameter: <Operator1<u32>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_9b1d5,
            _of: std::marker::PhantomData,
        },
    },));

pub static Operator1_CreateArgumentsType_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<u8, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>> {
            destroy: <Operator1<u8>>::compiler_dtor_de9f1,
            delete: |p0| unsafe {
                <Operator1<u8>>::compiler_dtor_de9f1(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<u8>>());
            },
            Equals: <Operator1<u8>>::compiler_Equals_Operator_ptr_const_51fc9,
            HashCode: <Operator1<u8>>::compiler_HashCode_const_78595,
            PrintToImpl: <Operator1<u8>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_ab87c,
            PrintParameter: <Operator1<u8>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_31dea,
            _of: std::marker::PhantomData,
        },
    },));

pub static Operator1_ElementsKind_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<u8, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>> {
            destroy: <Operator1<u8>>::compiler_dtor_557ac,
            delete: |p0| unsafe {
                <Operator1<u8>>::compiler_dtor_557ac(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<u8>>());
            },
            Equals: <Operator1<u8>>::compiler_Equals_Operator_ptr_const_0021d,
            HashCode: <Operator1<u8>>::compiler_HashCode_const_5323d,
            PrintToImpl: <Operator1<u8>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_9aa4e,
            PrintParameter: <Operator1<u8>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a8d6d,
            _of: std::marker::PhantomData,
        },
    },));

pub static Operator1_ExternalArrayType_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<u32, compiler_OpEqualTo_686cf<u32>, compiler_OpHash_b52b5<u32>> {
            destroy: <Operator1<u32>>::compiler_dtor_7377f,
            delete: |p0| unsafe {
                <Operator1<u32>>::compiler_dtor_7377f(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<u32>>());
            },
            Equals: <Operator1<u32>>::compiler_Equals_Operator_ptr_const_ceb3d,
            HashCode: <Operator1<u32>>::compiler_HashCode_const_3ac8b,
            PrintToImpl: <Operator1<u32>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5a0b3,
            PrintParameter: <Operator1<u32>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_d2b0b,
            _of: std::marker::PhantomData,
        },
    },));

pub static Operator1_ExternalReference_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<ExternalReference>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            ExternalReference,
            compiler_OpEqualTo_686cf<ExternalReference>,
            compiler_OpHash_b52b5<ExternalReference>,
        > {
            destroy: <Operator1<ExternalReference>>::compiler_dtor_11b4c,
            delete: |p0| unsafe {
                <Operator1<ExternalReference>>::compiler_dtor_11b4c(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<ExternalReference>>());
            },
            Equals: <Operator1<ExternalReference>>::compiler_Equals_Operator_ptr_const_b4108,
            HashCode: <Operator1<ExternalReference>>::compiler_HashCode_const_37fe9,
            PrintToImpl: <Operator1<ExternalReference>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_4bd0a,
            PrintParameter:
                <Operator1<ExternalReference>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_54fe0,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<ExternalReference> {
    #[inline]
    pub unsafe fn compiler_dtor_11b4c(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ExternalReference(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ExternalReference,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ExternalReference_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_b4108(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<ExternalReference> { _empty: 0, _of: std::marker::PhantomData }
            .call_ExternalReference_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_37fe9(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<ExternalReference> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExternalReference_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_54fe0(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::codegen::external_reference::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_4bd0a(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_54fe0(this, os, verbose);
    }
}

pub static Operator1_Float64_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<Float64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<Float64, compiler_OpEqualTo_686cf<Float64>, compiler_OpHash_b52b5<Float64>> {
            destroy: <Operator1<Float64>>::compiler_dtor_70735,
            delete: |p0| unsafe {
                <Operator1<Float64>>::compiler_dtor_70735(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<Float64>>());
            },
            Equals: <Operator1<Float64>>::compiler_Equals_Operator_ptr_const_9a26c,
            HashCode: <Operator1<Float64>>::compiler_HashCode_const_c2bbb,
            PrintToImpl: <Operator1<Float64>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e2b16,
            PrintParameter: <Operator1<Float64>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a87c3,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<Float64> {
    #[inline]
    pub unsafe fn compiler_dtor_70735(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_Float64(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: Float64,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_Float64_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_9a26c(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<Float64> { _empty: 0, _of: std::marker::PhantomData }
            .call_Float64_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_c2bbb(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<Float64> { _empty: 0, _of: std::marker::PhantomData }.call_Float64_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a87c3(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_Float64_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e2b16(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a87c3(this, os, verbose);
    }
}

pub type Operator1_Handle_FeedbackCell = Operator1<
    Handle<FeedbackCell>,
    compiler_OpEqualTo_47585<Handle<FeedbackCell>>,
    compiler_OpHash_e91c9<Handle<FeedbackCell>>,
>;

pub type Operator1_Handle_FeedbackCell_vtable = Operator1_vtable<
    Handle<FeedbackCell>,
    compiler_OpEqualTo_47585<Handle<FeedbackCell>>,
    compiler_OpHash_e91c9<Handle<FeedbackCell>>,
>;

pub static Operator1_Handle_FeedbackCell_VTABLE: rt::Const<(rt::VTable<Operator1_Handle_FeedbackCell_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_Handle_FeedbackCell_vtable {
            destroy: Operator1_Handle_FeedbackCell::compiler_dtor_bac83,
            delete: |p0| unsafe {
                Operator1_Handle_FeedbackCell::compiler_dtor_bac83(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_Handle_FeedbackCell>());
            },
            Equals: Operator1_Handle_FeedbackCell::compiler_Equals_Operator_ptr_const_354c9,
            HashCode: Operator1_Handle_FeedbackCell::compiler_HashCode_const_b9d1c,
            PrintToImpl: Operator1_Handle_FeedbackCell::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d5318,
            PrintParameter:
                Operator1_Handle_FeedbackCell::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_4bc6d,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1_Handle_FeedbackCell {
    #[inline]
    pub unsafe fn compiler_dtor_bac83(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_Handle_FeedbackCell(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: Handle<FeedbackCell>,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_Handle_FeedbackCell_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_354c9(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        Handle_equal_to::<FeedbackCell> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_b9d1c(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            Handle_hash::<FeedbackCell> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_4bc6d(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::handles::handles::op_shl::<FeedbackCell>(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d5318(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_4bc6d(this, os, verbose);
    }
}

pub type Operator1_Handle_HeapObject = Operator1<
    Handle<HeapObject>,
    compiler_OpEqualTo_47585<Handle<HeapObject>>,
    compiler_OpHash_e91c9<Handle<HeapObject>>,
>;

pub type Operator1_Handle_HeapObject_vtable = Operator1_vtable<
    Handle<HeapObject>,
    compiler_OpEqualTo_47585<Handle<HeapObject>>,
    compiler_OpHash_e91c9<Handle<HeapObject>>,
>;

pub static Operator1_Handle_HeapObject_VTABLE: rt::Const<(rt::VTable<Operator1_Handle_HeapObject_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_Handle_HeapObject_vtable {
            destroy: Operator1_Handle_HeapObject::compiler_dtor_89637,
            delete: |p0| unsafe {
                Operator1_Handle_HeapObject::compiler_dtor_89637(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1_Handle_HeapObject>());
            },
            Equals: Operator1_Handle_HeapObject::compiler_Equals_Operator_ptr_const_fd8c7,
            HashCode: Operator1_Handle_HeapObject::compiler_HashCode_const_02d3e,
            PrintToImpl: Operator1_Handle_HeapObject::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_8ec21,
            PrintParameter: Operator1_Handle_HeapObject::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_01438,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1_Handle_HeapObject {
    #[inline]
    pub unsafe fn compiler_dtor_89637(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_Handle_HeapObject(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: Handle<HeapObject>,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_Handle_HeapObject_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_fd8c7(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        Handle_equal_to::<HeapObject> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_02d3e(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            Handle_hash::<HeapObject> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_01438(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_HeapObject(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_8ec21(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_01438(this, os, verbose);
    }
}

pub static Operator1_MachineRepresentation_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<u8, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>> {
            destroy: <Operator1<u8>>::compiler_dtor_9f43a,
            delete: |p0| unsafe {
                <Operator1<u8>>::compiler_dtor_9f43a(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<u8>>());
            },
            Equals: <Operator1<u8>>::compiler_Equals_Operator_ptr_const_83e0d,
            HashCode: <Operator1<u8>>::compiler_HashCode_const_7c438,
            PrintToImpl: <Operator1<u8>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d31dd,
            PrintParameter: <Operator1<u8>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0513e,
            _of: std::marker::PhantomData,
        },
    },));

pub static Operator1_MachineType_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<MachineType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            MachineType,
            compiler_OpEqualTo_686cf<MachineType>,
            compiler_OpHash_b52b5<MachineType>,
        > {
            destroy: <Operator1<MachineType>>::compiler_dtor_52dbd,
            delete: |p0| unsafe {
                <Operator1<MachineType>>::compiler_dtor_52dbd(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<MachineType>>());
            },
            Equals: <Operator1<MachineType>>::compiler_Equals_Operator_ptr_const_16df9,
            HashCode: <Operator1<MachineType>>::compiler_HashCode_const_dc14e,
            PrintToImpl: <Operator1<MachineType>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_3102d,
            PrintParameter: <Operator1<MachineType>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_35c7a,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<MachineType> {
    #[inline]
    pub unsafe fn compiler_dtor_52dbd(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_MachineType(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: MachineType,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_MachineType_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_16df9(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<MachineType> { _empty: 0, _of: std::marker::PhantomData }
            .call_MachineType_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_dc14e(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<MachineType> { _empty: 0, _of: std::marker::PhantomData }
                .call_MachineType_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_35c7a(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::codegen::machine_type::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_3102d(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_35c7a(this, os, verbose);
    }
}

pub static Operator1_SilenceNanMode_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>> {
            destroy: <Operator1<i32>>::compiler_dtor_d12ee,
            delete: |p0| unsafe {
                <Operator1<i32>>::compiler_dtor_d12ee(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<i32>>());
            },
            Equals: <Operator1<i32>>::compiler_Equals_Operator_ptr_const_94008,
            HashCode: <Operator1<i32>>::compiler_HashCode_const_080cd,
            PrintToImpl: <Operator1<i32>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_4f870,
            PrintParameter: <Operator1<i32>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_7d5ae,
            _of: std::marker::PhantomData,
        },
    },));

pub static Operator1_ZoneCompactSet_MapRef_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<ZoneCompactSet<MapRef>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            ZoneCompactSet<MapRef>,
            compiler_OpEqualTo_686cf<ZoneCompactSet<MapRef>>,
            compiler_OpHash_b52b5<ZoneCompactSet<MapRef>>,
        > {
            destroy: <Operator1<ZoneCompactSet<MapRef>>>::compiler_dtor_3f36d,
            delete: |p0| unsafe {
                <Operator1<ZoneCompactSet<MapRef>>>::compiler_dtor_3f36d(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<ZoneCompactSet<MapRef>>>());
            },
            Equals: <Operator1<ZoneCompactSet<MapRef>>>::compiler_Equals_Operator_ptr_const_62fba,
            HashCode: <Operator1<ZoneCompactSet<MapRef>>>::compiler_HashCode_const_3208c,
            PrintToImpl:
                <Operator1<ZoneCompactSet<MapRef>>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_3412b,
            PrintParameter:
                <Operator1<ZoneCompactSet<MapRef>>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ecb88,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<ZoneCompactSet<MapRef>> {
    #[inline]
    pub unsafe fn compiler_dtor_3f36d(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ZoneCompactSet_MapRef(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ZoneCompactSet<MapRef>,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ZoneCompactSet_MapRef_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_62fba(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<ZoneCompactSet<MapRef>> { _empty: 0, _of: std::marker::PhantomData }
            .call_ZoneCompactSet_MapRef_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_3208c(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<ZoneCompactSet<MapRef>> { _empty: 0, _of: std::marker::PhantomData }
                .call_ZoneCompactSet_MapRef_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ecb88(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_MapRef(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_3412b(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ecb88(this, os, verbose);
    }
}

pub static Operator1_4b7a_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<TransitionAndStoreElementParameters>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: Operator1_vtable::<TransitionAndStoreElementParameters, compiler_OpEqualTo_686cf<TransitionAndStoreElementParameters>, compiler_OpHash_b52b5<TransitionAndStoreElementParameters>> { destroy: <Operator1<TransitionAndStoreElementParameters>>::compiler_dtor_95fd9, delete: |p0| unsafe {
        <Operator1<TransitionAndStoreElementParameters>>::compiler_dtor_95fd9(p0);
        ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<TransitionAndStoreElementParameters>>());
    }, Equals: <Operator1<TransitionAndStoreElementParameters>>::compiler_Equals_Operator_ptr_const_d270a, HashCode: <Operator1<TransitionAndStoreElementParameters>>::compiler_HashCode_const_27682, PrintToImpl: <Operator1<TransitionAndStoreElementParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_83239, PrintParameter: <Operator1<TransitionAndStoreElementParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0251a, _of: std::marker::PhantomData } },
));

impl Operator1<TransitionAndStoreElementParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_95fd9(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_TransitionAndStoreElementParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TransitionAndStoreElementParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_4b7a_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_d270a(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<TransitionAndStoreElementParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_TransitionAndStoreElementParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_27682(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<TransitionAndStoreElementParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_TransitionAndStoreElementParameters_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0251a(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_TransitionAndStoreElementParameters(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_83239(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0251a(this, os, verbose);
    }
}

pub static Operator1_6b58_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<TransitionAndStoreNonNumberElementParameters>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: Operator1_vtable::<TransitionAndStoreNonNumberElementParameters, compiler_OpEqualTo_686cf<TransitionAndStoreNonNumberElementParameters>, compiler_OpHash_b52b5<TransitionAndStoreNonNumberElementParameters>> { destroy: <Operator1<TransitionAndStoreNonNumberElementParameters>>::compiler_dtor_9aa50, delete: |p0| unsafe {
        <Operator1<TransitionAndStoreNonNumberElementParameters>>::compiler_dtor_9aa50(p0);
        ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<TransitionAndStoreNonNumberElementParameters>>());
    }, Equals: <Operator1<TransitionAndStoreNonNumberElementParameters>>::compiler_Equals_Operator_ptr_const_6eee8, HashCode: <Operator1<TransitionAndStoreNonNumberElementParameters>>::compiler_HashCode_const_50a6c, PrintToImpl: <Operator1<TransitionAndStoreNonNumberElementParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_83d15, PrintParameter: <Operator1<TransitionAndStoreNonNumberElementParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0a30b, _of: std::marker::PhantomData } },
));

impl Operator1<TransitionAndStoreNonNumberElementParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_9aa50(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_TransitionAndStoreNonNumberElementParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TransitionAndStoreNonNumberElementParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_6b58_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_6eee8(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<TransitionAndStoreNonNumberElementParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_TransitionAndStoreNonNumberElementParameters_ref(
                Self::parameter(this),
                Self::parameter(Self::Cast(other)),
            )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_50a6c(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<TransitionAndStoreNonNumberElementParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_TransitionAndStoreNonNumberElementParameters_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0a30b(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_TransitionAndStoreNonNumberElementParameters(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_83d15(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0a30b(this, os, verbose);
    }
}

pub static Operator1_f154_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<TransitionAndStoreNumberElementParameters>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: Operator1_vtable::<TransitionAndStoreNumberElementParameters, compiler_OpEqualTo_686cf<TransitionAndStoreNumberElementParameters>, compiler_OpHash_b52b5<TransitionAndStoreNumberElementParameters>> { destroy: <Operator1<TransitionAndStoreNumberElementParameters>>::compiler_dtor_c9442, delete: |p0| unsafe {
        <Operator1<TransitionAndStoreNumberElementParameters>>::compiler_dtor_c9442(p0);
        ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<TransitionAndStoreNumberElementParameters>>());
    }, Equals: <Operator1<TransitionAndStoreNumberElementParameters>>::compiler_Equals_Operator_ptr_const_b6f02, HashCode: <Operator1<TransitionAndStoreNumberElementParameters>>::compiler_HashCode_const_9e6b5, PrintToImpl: <Operator1<TransitionAndStoreNumberElementParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_135df, PrintParameter: <Operator1<TransitionAndStoreNumberElementParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_c1ec7, _of: std::marker::PhantomData } },
));

impl Operator1<TransitionAndStoreNumberElementParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_c9442(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_TransitionAndStoreNumberElementParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TransitionAndStoreNumberElementParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_f154_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_b6f02(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<TransitionAndStoreNumberElementParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_TransitionAndStoreNumberElementParameters_ref(
                *Self::parameter(this),
                *Self::parameter(Self::Cast(other)),
            )
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_9e6b5(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<TransitionAndStoreNumberElementParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_TransitionAndStoreNumberElementParameters_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_c1ec7(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_TransitionAndStoreNumberElementParameters(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_135df(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_c1ec7(this, os, verbose);
    }
}

pub static Operator1_AllocateParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<AllocateParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            AllocateParameters,
            compiler_OpEqualTo_686cf<AllocateParameters>,
            compiler_OpHash_b52b5<AllocateParameters>,
        > {
            destroy: <Operator1<AllocateParameters>>::compiler_dtor_4caa7,
            delete: |p0| unsafe {
                <Operator1<AllocateParameters>>::compiler_dtor_4caa7(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<AllocateParameters>>());
            },
            Equals: <Operator1<AllocateParameters>>::compiler_Equals_Operator_ptr_const_f4bb2,
            HashCode: <Operator1<AllocateParameters>>::compiler_HashCode_const_32439,
            PrintToImpl: <Operator1<AllocateParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_4f557,
            PrintParameter:
                <Operator1<AllocateParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_6896c,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<AllocateParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_4caa7(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_AllocateParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AllocateParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_AllocateParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_f4bb2(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<AllocateParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_AllocateParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_32439(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<AllocateParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_AllocateParameters_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_6896c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_AllocateParameters(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_4f557(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_6896c(this, os, verbose);
    }
}

pub static Operator1_AssertNotNullParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<AssertNotNullParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        AssertNotNullParameters,
        compiler_OpEqualTo_686cf<AssertNotNullParameters>,
        compiler_OpHash_b52b5<AssertNotNullParameters>,
    > {
        destroy: <Operator1<AssertNotNullParameters>>::compiler_dtor_689e0,
        delete: |p0| unsafe {
            <Operator1<AssertNotNullParameters>>::compiler_dtor_689e0(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<AssertNotNullParameters>>());
        },
        Equals: <Operator1<AssertNotNullParameters>>::compiler_Equals_Operator_ptr_const_7cf36,
        HashCode: <Operator1<AssertNotNullParameters>>::compiler_HashCode_const_e4ce6,
        PrintToImpl: <Operator1<AssertNotNullParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25937,
        PrintParameter:
            <Operator1<AssertNotNullParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_eb62c,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<AssertNotNullParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_689e0(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_AssertNotNullParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AssertNotNullParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_AssertNotNullParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_7cf36(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<AssertNotNullParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_AssertNotNullParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_e4ce6(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<AssertNotNullParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_AssertNotNullParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_eb62c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_AssertNotNullParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25937(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_eb62c(this, os, verbose);
    }
}

pub static Operator1_AssertParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<AssertParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            AssertParameters,
            compiler_OpEqualTo_686cf<AssertParameters>,
            compiler_OpHash_b52b5<AssertParameters>,
        > {
            destroy: <Operator1<AssertParameters>>::compiler_dtor_cd7b4,
            delete: |p0| unsafe {
                <Operator1<AssertParameters>>::compiler_dtor_cd7b4(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<AssertParameters>>());
            },
            Equals: <Operator1<AssertParameters>>::compiler_Equals_Operator_ptr_const_8f838,
            HashCode: <Operator1<AssertParameters>>::compiler_HashCode_const_72467,
            PrintToImpl: <Operator1<AssertParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_65af0,
            PrintParameter:
                <Operator1<AssertParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0cbc8,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<AssertParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_cd7b4(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_AssertParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AssertParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_AssertParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_8f838(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<AssertParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_AssertParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_72467(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<AssertParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_AssertParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0cbc8(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_AssertParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_65af0(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0cbc8(this, os, verbose);
    }
}

pub static Operator1_AtomicLoadParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<AtomicLoadParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            AtomicLoadParameters,
            compiler_OpEqualTo_686cf<AtomicLoadParameters>,
            compiler_OpHash_b52b5<AtomicLoadParameters>,
        > {
            destroy: <Operator1<AtomicLoadParameters>>::compiler_dtor_f779a,
            delete: |p0| unsafe {
                <Operator1<AtomicLoadParameters>>::compiler_dtor_f779a(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<AtomicLoadParameters>>());
            },
            Equals: <Operator1<AtomicLoadParameters>>::compiler_Equals_Operator_ptr_const_59155,
            HashCode: <Operator1<AtomicLoadParameters>>::compiler_HashCode_const_fbbe7,
            PrintToImpl: <Operator1<AtomicLoadParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_94d04,
            PrintParameter:
                <Operator1<AtomicLoadParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_541d0,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<AtomicLoadParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_f779a(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_AtomicLoadParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AtomicLoadParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_AtomicLoadParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_59155(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<AtomicLoadParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_AtomicLoadParameters_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_fbbe7(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<AtomicLoadParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_AtomicLoadParameters_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_541d0(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_AtomicLoadParameters(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_94d04(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_541d0(this, os, verbose);
    }
}

pub static Operator1_AtomicOpParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<AtomicOpParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            AtomicOpParameters,
            compiler_OpEqualTo_686cf<AtomicOpParameters>,
            compiler_OpHash_b52b5<AtomicOpParameters>,
        > {
            destroy: <Operator1<AtomicOpParameters>>::compiler_dtor_e2771,
            delete: |p0| unsafe {
                <Operator1<AtomicOpParameters>>::compiler_dtor_e2771(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<AtomicOpParameters>>());
            },
            Equals: <Operator1<AtomicOpParameters>>::compiler_Equals_Operator_ptr_const_0cdad,
            HashCode: <Operator1<AtomicOpParameters>>::compiler_HashCode_const_4b867,
            PrintToImpl: <Operator1<AtomicOpParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_0cb5f,
            PrintParameter:
                <Operator1<AtomicOpParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_f3767,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<AtomicOpParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_e2771(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_AtomicOpParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AtomicOpParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_AtomicOpParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_0cdad(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<AtomicOpParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_AtomicOpParameters_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_4b867(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<AtomicOpParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_AtomicOpParameters_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_f3767(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_AtomicOpParameters(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_0cb5f(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_f3767(this, os, verbose);
    }
}

pub static Operator1_AtomicStoreParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<AtomicStoreParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            AtomicStoreParameters,
            compiler_OpEqualTo_686cf<AtomicStoreParameters>,
            compiler_OpHash_b52b5<AtomicStoreParameters>,
        > {
            destroy: <Operator1<AtomicStoreParameters>>::compiler_dtor_25bea,
            delete: |p0| unsafe {
                <Operator1<AtomicStoreParameters>>::compiler_dtor_25bea(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<AtomicStoreParameters>>());
            },
            Equals: <Operator1<AtomicStoreParameters>>::compiler_Equals_Operator_ptr_const_c6458,
            HashCode: <Operator1<AtomicStoreParameters>>::compiler_HashCode_const_e28f5,
            PrintToImpl:
                <Operator1<AtomicStoreParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_346a2,
            PrintParameter:
                <Operator1<AtomicStoreParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_5b08c,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<AtomicStoreParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_25bea(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_AtomicStoreParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AtomicStoreParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_AtomicStoreParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_c6458(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<AtomicStoreParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_AtomicStoreParameters_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_e28f5(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<AtomicStoreParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_AtomicStoreParameters_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_5b08c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_AtomicStoreParameters(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_346a2(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_5b08c(this, os, verbose);
    }
}

pub static Operator1_BigIntOperationHint_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<u8, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>> {
            destroy: <Operator1<u8>>::compiler_dtor_38900,
            delete: |p0| unsafe {
                <Operator1<u8>>::compiler_dtor_38900(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<u8>>());
            },
            Equals: <Operator1<u8>>::compiler_Equals_Operator_ptr_const_f4236,
            HashCode: <Operator1<u8>>::compiler_HashCode_const_e5821,
            PrintToImpl: <Operator1<u8>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_3333b,
            PrintParameter: <Operator1<u8>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_27d2f,
            _of: std::marker::PhantomData,
        },
    },));

pub static Operator1_BigIntOperationParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<BigIntOperationParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        BigIntOperationParameters,
        compiler_OpEqualTo_686cf<BigIntOperationParameters>,
        compiler_OpHash_b52b5<BigIntOperationParameters>,
    > {
        destroy: <Operator1<BigIntOperationParameters>>::compiler_dtor_041ea,
        delete: |p0| unsafe {
            <Operator1<BigIntOperationParameters>>::compiler_dtor_041ea(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<BigIntOperationParameters>>());
        },
        Equals: <Operator1<BigIntOperationParameters>>::compiler_Equals_Operator_ptr_const_0efc1,
        HashCode: <Operator1<BigIntOperationParameters>>::compiler_HashCode_const_7cde2,
        PrintToImpl:
            <Operator1<BigIntOperationParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_2475a,
        PrintParameter:
            <Operator1<BigIntOperationParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_b79f4,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<BigIntOperationParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_041ea(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_BigIntOperationParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: BigIntOperationParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_BigIntOperationParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_0efc1(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<BigIntOperationParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_BigIntOperationParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_7cde2(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<BigIntOperationParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_BigIntOperationParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_b79f4(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_BigIntOperationParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_2475a(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_b79f4(this, os, verbose);
    }
}

pub static Operator1_BranchParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<BranchParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            BranchParameters,
            compiler_OpEqualTo_686cf<BranchParameters>,
            compiler_OpHash_b52b5<BranchParameters>,
        > {
            destroy: <Operator1<BranchParameters>>::compiler_dtor_73284,
            delete: |p0| unsafe {
                <Operator1<BranchParameters>>::compiler_dtor_73284(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<BranchParameters>>());
            },
            Equals: <Operator1<BranchParameters>>::compiler_Equals_Operator_ptr_const_37331,
            HashCode: <Operator1<BranchParameters>>::compiler_HashCode_const_3aadb,
            PrintToImpl: <Operator1<BranchParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5f09c,
            PrintParameter:
                <Operator1<BranchParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cb8ee,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<BranchParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_73284(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_BranchParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: BranchParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_BranchParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_37331(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<BranchParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_BranchParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_3aadb(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<BranchParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_BranchParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cb8ee(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_BranchParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5f09c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cb8ee(this, os, verbose);
    }
}

pub static Operator1_CallForwardVarargsParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<CallForwardVarargsParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        CallForwardVarargsParameters,
        compiler_OpEqualTo_686cf<CallForwardVarargsParameters>,
        compiler_OpHash_b52b5<CallForwardVarargsParameters>,
    > {
        destroy: <Operator1<CallForwardVarargsParameters>>::compiler_dtor_72669,
        delete: |p0| unsafe {
            <Operator1<CallForwardVarargsParameters>>::compiler_dtor_72669(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CallForwardVarargsParameters>>());
        },
        Equals: <Operator1<CallForwardVarargsParameters>>::compiler_Equals_Operator_ptr_const_af7ce,
        HashCode: <Operator1<CallForwardVarargsParameters>>::compiler_HashCode_const_56e86,
        PrintToImpl:
            <Operator1<CallForwardVarargsParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_22acd,
        PrintParameter:
            <Operator1<CallForwardVarargsParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_14682,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<CallForwardVarargsParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_72669(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CallForwardVarargsParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CallForwardVarargsParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CallForwardVarargsParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_af7ce(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CallForwardVarargsParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CallForwardVarargsParameters_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_56e86(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CallForwardVarargsParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CallForwardVarargsParameters_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_14682(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CallForwardVarargsParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_22acd(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_14682(this, os, verbose);
    }
}

pub static Operator1_CallParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<CallParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            CallParameters,
            compiler_OpEqualTo_686cf<CallParameters>,
            compiler_OpHash_b52b5<CallParameters>,
        > {
            destroy: <Operator1<CallParameters>>::compiler_dtor_3a2c5,
            delete: |p0| unsafe {
                <Operator1<CallParameters>>::compiler_dtor_3a2c5(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CallParameters>>());
            },
            Equals: <Operator1<CallParameters>>::compiler_Equals_Operator_ptr_const_85bf5,
            HashCode: <Operator1<CallParameters>>::compiler_HashCode_const_0f646,
            PrintToImpl: <Operator1<CallParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_82dc5,
            PrintParameter: <Operator1<CallParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a4e4d,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<CallParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_3a2c5(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CallParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CallParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CallParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_85bf5(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CallParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CallParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_0f646(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CallParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CallParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a4e4d(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CallParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_82dc5(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a4e4d(this, os, verbose);
    }
}

pub static Operator1_CallRuntimeParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<CallRuntimeParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            CallRuntimeParameters,
            compiler_OpEqualTo_686cf<CallRuntimeParameters>,
            compiler_OpHash_b52b5<CallRuntimeParameters>,
        > {
            destroy: <Operator1<CallRuntimeParameters>>::compiler_dtor_fa3e2,
            delete: |p0| unsafe {
                <Operator1<CallRuntimeParameters>>::compiler_dtor_fa3e2(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CallRuntimeParameters>>());
            },
            Equals: <Operator1<CallRuntimeParameters>>::compiler_Equals_Operator_ptr_const_aafcf,
            HashCode: <Operator1<CallRuntimeParameters>>::compiler_HashCode_const_d734b,
            PrintToImpl:
                <Operator1<CallRuntimeParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_12bbc,
            PrintParameter:
                <Operator1<CallRuntimeParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_8efee,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<CallRuntimeParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_fa3e2(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CallRuntimeParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CallRuntimeParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CallRuntimeParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_aafcf(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CallRuntimeParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CallRuntimeParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_d734b(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CallRuntimeParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CallRuntimeParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_8efee(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CallRuntimeParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_12bbc(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_8efee(this, os, verbose);
    }
}

pub static Operator1_CheckBoundsParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<CheckBoundsParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            CheckBoundsParameters,
            compiler_OpEqualTo_686cf<CheckBoundsParameters>,
            compiler_OpHash_b52b5<CheckBoundsParameters>,
        > {
            destroy: <Operator1<CheckBoundsParameters>>::compiler_dtor_9421c,
            delete: |p0| unsafe {
                <Operator1<CheckBoundsParameters>>::compiler_dtor_9421c(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckBoundsParameters>>());
            },
            Equals: <Operator1<CheckBoundsParameters>>::compiler_Equals_Operator_ptr_const_d2d1b,
            HashCode: <Operator1<CheckBoundsParameters>>::compiler_HashCode_const_f8020,
            PrintToImpl:
                <Operator1<CheckBoundsParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_c3f75,
            PrintParameter:
                <Operator1<CheckBoundsParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_6c813,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<CheckBoundsParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_9421c(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CheckBoundsParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckBoundsParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckBoundsParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_d2d1b(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CheckBoundsParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CheckBoundsParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_f8020(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CheckBoundsParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CheckBoundsParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_6c813(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckBoundsParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_c3f75(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_6c813(this, os, verbose);
    }
}

pub static Operator1_CheckFloat64HoleParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<CheckFloat64HoleParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        CheckFloat64HoleParameters,
        compiler_OpEqualTo_686cf<CheckFloat64HoleParameters>,
        compiler_OpHash_b52b5<CheckFloat64HoleParameters>,
    > {
        destroy: <Operator1<CheckFloat64HoleParameters>>::compiler_dtor_507c8,
        delete: |p0| unsafe {
            <Operator1<CheckFloat64HoleParameters>>::compiler_dtor_507c8(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckFloat64HoleParameters>>());
        },
        Equals: <Operator1<CheckFloat64HoleParameters>>::compiler_Equals_Operator_ptr_const_a0a54,
        HashCode: <Operator1<CheckFloat64HoleParameters>>::compiler_HashCode_const_e4c9a,
        PrintToImpl:
            <Operator1<CheckFloat64HoleParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_fd653,
        PrintParameter:
            <Operator1<CheckFloat64HoleParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_803e9,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<CheckFloat64HoleParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_507c8(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CheckFloat64HoleParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckFloat64HoleParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckFloat64HoleParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_a0a54(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CheckFloat64HoleParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CheckFloat64HoleParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_e4c9a(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CheckFloat64HoleParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CheckFloat64HoleParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_803e9(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckFloat64HoleParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_fd653(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_803e9(this, os, verbose);
    }
}

pub static Operator1_CheckForMinusZeroMode_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<u8, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>> {
            destroy: <Operator1<u8>>::compiler_dtor_f5b85,
            delete: |p0| unsafe {
                <Operator1<u8>>::compiler_dtor_f5b85(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<u8>>());
            },
            Equals: <Operator1<u8>>::compiler_Equals_Operator_ptr_const_dfb44,
            HashCode: <Operator1<u8>>::compiler_HashCode_const_e070c,
            PrintToImpl: <Operator1<u8>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e523d,
            PrintParameter: <Operator1<u8>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_21952,
            _of: std::marker::PhantomData,
        },
    },));

pub static Operator1_CheckHomomorphicParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<CheckHomomorphicParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        CheckHomomorphicParameters,
        compiler_OpEqualTo_686cf<CheckHomomorphicParameters>,
        compiler_OpHash_b52b5<CheckHomomorphicParameters>,
    > {
        destroy: <Operator1<CheckHomomorphicParameters>>::compiler_dtor_757ed,
        delete: |p0| unsafe {
            <Operator1<CheckHomomorphicParameters>>::compiler_dtor_757ed(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckHomomorphicParameters>>());
        },
        Equals: <Operator1<CheckHomomorphicParameters>>::compiler_Equals_Operator_ptr_const_ef36f,
        HashCode: <Operator1<CheckHomomorphicParameters>>::compiler_HashCode_const_0014e,
        PrintToImpl:
            <Operator1<CheckHomomorphicParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_2e8e2,
        PrintParameter:
            <Operator1<CheckHomomorphicParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_af08c,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<CheckHomomorphicParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_757ed(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CheckHomomorphicParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckHomomorphicParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckHomomorphicParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_ef36f(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CheckHomomorphicParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CheckHomomorphicParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_0014e(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CheckHomomorphicParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CheckHomomorphicParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_af08c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckHomomorphicParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_2e8e2(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_af08c(this, os, verbose);
    }
}

pub static Operator1_CheckIfParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<CheckIfParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            CheckIfParameters,
            compiler_OpEqualTo_686cf<CheckIfParameters>,
            compiler_OpHash_b52b5<CheckIfParameters>,
        > {
            destroy: <Operator1<CheckIfParameters>>::compiler_dtor_a6128,
            delete: |p0| unsafe {
                <Operator1<CheckIfParameters>>::compiler_dtor_a6128(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckIfParameters>>());
            },
            Equals: <Operator1<CheckIfParameters>>::compiler_Equals_Operator_ptr_const_29591,
            HashCode: <Operator1<CheckIfParameters>>::compiler_HashCode_const_9b0da,
            PrintToImpl: <Operator1<CheckIfParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_1db14,
            PrintParameter:
                <Operator1<CheckIfParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_463eb,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<CheckIfParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_a6128(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CheckIfParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckIfParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckIfParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_29591(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CheckIfParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CheckIfParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_9b0da(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CheckIfParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CheckIfParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_463eb(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckIfParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_1db14(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_463eb(this, os, verbose);
    }
}

pub static Operator1_CheckMapsParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<CheckMapsParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            CheckMapsParameters,
            compiler_OpEqualTo_686cf<CheckMapsParameters>,
            compiler_OpHash_b52b5<CheckMapsParameters>,
        > {
            destroy: <Operator1<CheckMapsParameters>>::compiler_dtor_c6b08,
            delete: |p0| unsafe {
                <Operator1<CheckMapsParameters>>::compiler_dtor_c6b08(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckMapsParameters>>());
            },
            Equals: <Operator1<CheckMapsParameters>>::compiler_Equals_Operator_ptr_const_41bd2,
            HashCode: <Operator1<CheckMapsParameters>>::compiler_HashCode_const_108bb,
            PrintToImpl: <Operator1<CheckMapsParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_215a7,
            PrintParameter:
                <Operator1<CheckMapsParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_f68c6,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<CheckMapsParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_c6b08(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CheckMapsParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckMapsParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckMapsParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_41bd2(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CheckMapsParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CheckMapsParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_108bb(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CheckMapsParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CheckMapsParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_f68c6(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckMapsParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_215a7(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_f68c6(this, os, verbose);
    }
}

pub static Operator1_CheckMinusZeroParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<CheckMinusZeroParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        CheckMinusZeroParameters,
        compiler_OpEqualTo_686cf<CheckMinusZeroParameters>,
        compiler_OpHash_b52b5<CheckMinusZeroParameters>,
    > {
        destroy: <Operator1<CheckMinusZeroParameters>>::compiler_dtor_f230b,
        delete: |p0| unsafe {
            <Operator1<CheckMinusZeroParameters>>::compiler_dtor_f230b(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckMinusZeroParameters>>());
        },
        Equals: <Operator1<CheckMinusZeroParameters>>::compiler_Equals_Operator_ptr_const_cd402,
        HashCode: <Operator1<CheckMinusZeroParameters>>::compiler_HashCode_const_2e18d,
        PrintToImpl: <Operator1<CheckMinusZeroParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_75f38,
        PrintParameter:
            <Operator1<CheckMinusZeroParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_1aa22,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<CheckMinusZeroParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_f230b(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CheckMinusZeroParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckMinusZeroParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckMinusZeroParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_cd402(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CheckMinusZeroParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CheckMinusZeroParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_2e18d(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CheckMinusZeroParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CheckMinusZeroParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_1aa22(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckMinusZeroParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_75f38(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_1aa22(this, os, verbose);
    }
}

pub static Operator1_CheckParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<CheckParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            CheckParameters,
            compiler_OpEqualTo_686cf<CheckParameters>,
            compiler_OpHash_b52b5<CheckParameters>,
        > {
            destroy: <Operator1<CheckParameters>>::compiler_dtor_ac0f5,
            delete: |p0| unsafe {
                <Operator1<CheckParameters>>::compiler_dtor_ac0f5(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckParameters>>());
            },
            Equals: <Operator1<CheckParameters>>::compiler_Equals_Operator_ptr_const_717db,
            HashCode: <Operator1<CheckParameters>>::compiler_HashCode_const_19234,
            PrintToImpl: <Operator1<CheckParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_0ba41,
            PrintParameter:
                <Operator1<CheckParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_6f42e,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<CheckParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_ac0f5(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CheckParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_717db(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CheckParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CheckParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_19234(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CheckParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CheckParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_6f42e(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_0ba41(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_6f42e(this, os, verbose);
    }
}

pub static Operator1_CheckTaggedInputParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<CheckTaggedInputParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        CheckTaggedInputParameters,
        compiler_OpEqualTo_686cf<CheckTaggedInputParameters>,
        compiler_OpHash_b52b5<CheckTaggedInputParameters>,
    > {
        destroy: <Operator1<CheckTaggedInputParameters>>::compiler_dtor_2760a,
        delete: |p0| unsafe {
            <Operator1<CheckTaggedInputParameters>>::compiler_dtor_2760a(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckTaggedInputParameters>>());
        },
        Equals: <Operator1<CheckTaggedInputParameters>>::compiler_Equals_Operator_ptr_const_16886,
        HashCode: <Operator1<CheckTaggedInputParameters>>::compiler_HashCode_const_89ee4,
        PrintToImpl:
            <Operator1<CheckTaggedInputParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_29d79,
        PrintParameter:
            <Operator1<CheckTaggedInputParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_d1696,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<CheckTaggedInputParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_2760a(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CheckTaggedInputParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckTaggedInputParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CheckTaggedInputParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_16886(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CheckTaggedInputParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CheckTaggedInputParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_89ee4(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CheckTaggedInputParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CheckTaggedInputParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_d1696(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CheckTaggedInputParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_29d79(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_d1696(this, os, verbose);
    }
}

pub static Operator1_CloneObjectParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<CloneObjectParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            CloneObjectParameters,
            compiler_OpEqualTo_686cf<CloneObjectParameters>,
            compiler_OpHash_b52b5<CloneObjectParameters>,
        > {
            destroy: <Operator1<CloneObjectParameters>>::compiler_dtor_ed3a0,
            delete: |p0| unsafe {
                <Operator1<CloneObjectParameters>>::compiler_dtor_ed3a0(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CloneObjectParameters>>());
            },
            Equals: <Operator1<CloneObjectParameters>>::compiler_Equals_Operator_ptr_const_d8d1b,
            HashCode: <Operator1<CloneObjectParameters>>::compiler_HashCode_const_10fd6,
            PrintToImpl:
                <Operator1<CloneObjectParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e2539,
            PrintParameter:
                <Operator1<CloneObjectParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_baf29,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<CloneObjectParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_ed3a0(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CloneObjectParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CloneObjectParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CloneObjectParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_d8d1b(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CloneObjectParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CloneObjectParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_10fd6(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CloneObjectParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CloneObjectParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_baf29(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CloneObjectParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e2539(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_baf29(this, os, verbose);
    }
}

pub static Operator1_f043_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<ConstructForwardVarargsParameters>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: Operator1_vtable::<ConstructForwardVarargsParameters, compiler_OpEqualTo_686cf<ConstructForwardVarargsParameters>, compiler_OpHash_b52b5<ConstructForwardVarargsParameters>> { destroy: <Operator1<ConstructForwardVarargsParameters>>::compiler_dtor_24710, delete: |p0| unsafe {
        <Operator1<ConstructForwardVarargsParameters>>::compiler_dtor_24710(p0);
        ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<ConstructForwardVarargsParameters>>());
    }, Equals: <Operator1<ConstructForwardVarargsParameters>>::compiler_Equals_Operator_ptr_const_0e86f, HashCode: <Operator1<ConstructForwardVarargsParameters>>::compiler_HashCode_const_b3e4d, PrintToImpl: <Operator1<ConstructForwardVarargsParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_7dd2b, PrintParameter: <Operator1<ConstructForwardVarargsParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_28819, _of: std::marker::PhantomData } },
));

impl Operator1<ConstructForwardVarargsParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_24710(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ConstructForwardVarargsParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ConstructForwardVarargsParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_f043_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_0e86f(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<ConstructForwardVarargsParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_ConstructForwardVarargsParameters_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_b3e4d(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<ConstructForwardVarargsParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_ConstructForwardVarargsParameters_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_28819(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ConstructForwardVarargsParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_7dd2b(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_28819(this, os, verbose);
    }
}

pub static Operator1_ConstructParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<ConstructParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            ConstructParameters,
            compiler_OpEqualTo_686cf<ConstructParameters>,
            compiler_OpHash_b52b5<ConstructParameters>,
        > {
            destroy: <Operator1<ConstructParameters>>::compiler_dtor_ca9d9,
            delete: |p0| unsafe {
                <Operator1<ConstructParameters>>::compiler_dtor_ca9d9(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<ConstructParameters>>());
            },
            Equals: <Operator1<ConstructParameters>>::compiler_Equals_Operator_ptr_const_e44ee,
            HashCode: <Operator1<ConstructParameters>>::compiler_HashCode_const_b59ee,
            PrintToImpl: <Operator1<ConstructParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_eb870,
            PrintParameter:
                <Operator1<ConstructParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_b3f80,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<ConstructParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_ca9d9(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ConstructParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ConstructParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ConstructParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_e44ee(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<ConstructParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_ConstructParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_b59ee(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<ConstructParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_ConstructParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_b3f80(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ConstructParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_eb870(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_b3f80(this, os, verbose);
    }
}

pub static Operator1_ContextAccess_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<ContextAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            ContextAccess,
            compiler_OpEqualTo_686cf<ContextAccess>,
            compiler_OpHash_b52b5<ContextAccess>,
        > {
            destroy: <Operator1<ContextAccess>>::compiler_dtor_06886,
            delete: |p0| unsafe {
                <Operator1<ContextAccess>>::compiler_dtor_06886(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<ContextAccess>>());
            },
            Equals: <Operator1<ContextAccess>>::compiler_Equals_Operator_ptr_const_16566,
            HashCode: <Operator1<ContextAccess>>::compiler_HashCode_const_44679,
            PrintToImpl: <Operator1<ContextAccess>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d4319,
            PrintParameter: <Operator1<ContextAccess>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_76385,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<ContextAccess> {
    #[inline]
    pub unsafe fn compiler_dtor_06886(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ContextAccess(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ContextAccess,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ContextAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_16566(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<ContextAccess> { _empty: 0, _of: std::marker::PhantomData }
            .call_ContextAccess_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_44679(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<ContextAccess> { _empty: 0, _of: std::marker::PhantomData }
                .call_ContextAccess_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_76385(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ContextAccess_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d4319(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_76385(this, os, verbose);
    }
}

pub static Operator1_CreateArrayIteratorParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<CreateArrayIteratorParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        CreateArrayIteratorParameters,
        compiler_OpEqualTo_686cf<CreateArrayIteratorParameters>,
        compiler_OpHash_b52b5<CreateArrayIteratorParameters>,
    > {
        destroy: <Operator1<CreateArrayIteratorParameters>>::compiler_dtor_20f90,
        delete: |p0| unsafe {
            <Operator1<CreateArrayIteratorParameters>>::compiler_dtor_20f90(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CreateArrayIteratorParameters>>());
        },
        Equals: <Operator1<CreateArrayIteratorParameters>>::compiler_Equals_Operator_ptr_const_410b6,
        HashCode: <Operator1<CreateArrayIteratorParameters>>::compiler_HashCode_const_863cf,
        PrintToImpl:
            <Operator1<CreateArrayIteratorParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_78689,
        PrintParameter:
            <Operator1<CreateArrayIteratorParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a3279,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<CreateArrayIteratorParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_20f90(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CreateArrayIteratorParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateArrayIteratorParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CreateArrayIteratorParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_410b6(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CreateArrayIteratorParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CreateArrayIteratorParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_863cf(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CreateArrayIteratorParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CreateArrayIteratorParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a3279(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CreateArrayIteratorParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_78689(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a3279(this, os, verbose);
    }
}

pub static Operator1_CreateArrayParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<CreateArrayParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            CreateArrayParameters,
            compiler_OpEqualTo_686cf<CreateArrayParameters>,
            compiler_OpHash_b52b5<CreateArrayParameters>,
        > {
            destroy: <Operator1<CreateArrayParameters>>::compiler_dtor_ee642,
            delete: |p0| unsafe {
                <Operator1<CreateArrayParameters>>::compiler_dtor_ee642(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CreateArrayParameters>>());
            },
            Equals: <Operator1<CreateArrayParameters>>::compiler_Equals_Operator_ptr_const_0344c,
            HashCode: <Operator1<CreateArrayParameters>>::compiler_HashCode_const_c2cab,
            PrintToImpl:
                <Operator1<CreateArrayParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_16e4b,
            PrintParameter:
                <Operator1<CreateArrayParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_71cb2,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<CreateArrayParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_ee642(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CreateArrayParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateArrayParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CreateArrayParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_0344c(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CreateArrayParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CreateArrayParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_c2cab(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CreateArrayParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CreateArrayParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_71cb2(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CreateArrayParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_16e4b(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_71cb2(this, os, verbose);
    }
}

pub static Operator1_CreateBoundFunctionParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<CreateBoundFunctionParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        CreateBoundFunctionParameters,
        compiler_OpEqualTo_686cf<CreateBoundFunctionParameters>,
        compiler_OpHash_b52b5<CreateBoundFunctionParameters>,
    > {
        destroy: <Operator1<CreateBoundFunctionParameters>>::compiler_dtor_c8675,
        delete: |p0| unsafe {
            <Operator1<CreateBoundFunctionParameters>>::compiler_dtor_c8675(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CreateBoundFunctionParameters>>());
        },
        Equals: <Operator1<CreateBoundFunctionParameters>>::compiler_Equals_Operator_ptr_const_e3ee3,
        HashCode: <Operator1<CreateBoundFunctionParameters>>::compiler_HashCode_const_d6a18,
        PrintToImpl:
            <Operator1<CreateBoundFunctionParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_3e31c,
        PrintParameter:
            <Operator1<CreateBoundFunctionParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_60544,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<CreateBoundFunctionParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_c8675(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CreateBoundFunctionParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateBoundFunctionParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CreateBoundFunctionParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_e3ee3(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CreateBoundFunctionParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CreateBoundFunctionParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_d6a18(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CreateBoundFunctionParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CreateBoundFunctionParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_60544(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CreateBoundFunctionParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_3e31c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_60544(this, os, verbose);
    }
}

pub static Operator1_304b_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<CreateCollectionIteratorParameters>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: Operator1_vtable::<CreateCollectionIteratorParameters, compiler_OpEqualTo_686cf<CreateCollectionIteratorParameters>, compiler_OpHash_b52b5<CreateCollectionIteratorParameters>> { destroy: <Operator1<CreateCollectionIteratorParameters>>::compiler_dtor_9e914, delete: |p0| unsafe {
        <Operator1<CreateCollectionIteratorParameters>>::compiler_dtor_9e914(p0);
        ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CreateCollectionIteratorParameters>>());
    }, Equals: <Operator1<CreateCollectionIteratorParameters>>::compiler_Equals_Operator_ptr_const_bf78d, HashCode: <Operator1<CreateCollectionIteratorParameters>>::compiler_HashCode_const_651e7, PrintToImpl: <Operator1<CreateCollectionIteratorParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_dd2c9, PrintParameter: <Operator1<CreateCollectionIteratorParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_fd033, _of: std::marker::PhantomData } },
));

impl Operator1<CreateCollectionIteratorParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_9e914(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CreateCollectionIteratorParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateCollectionIteratorParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_304b_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_bf78d(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CreateCollectionIteratorParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CreateCollectionIteratorParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_651e7(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CreateCollectionIteratorParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CreateCollectionIteratorParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_fd033(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CreateCollectionIteratorParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_dd2c9(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_fd033(this, os, verbose);
    }
}

pub static Operator1_CreateFunctionContextParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<CreateFunctionContextParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        CreateFunctionContextParameters,
        compiler_OpEqualTo_686cf<CreateFunctionContextParameters>,
        compiler_OpHash_b52b5<CreateFunctionContextParameters>,
    > {
        destroy: <Operator1<CreateFunctionContextParameters>>::compiler_dtor_55133,
        delete: |p0| unsafe {
            <Operator1<CreateFunctionContextParameters>>::compiler_dtor_55133(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CreateFunctionContextParameters>>());
        },
        Equals: <Operator1<CreateFunctionContextParameters>>::compiler_Equals_Operator_ptr_const_4fca3,
        HashCode: <Operator1<CreateFunctionContextParameters>>::compiler_HashCode_const_61cd6,
        PrintToImpl:
            <Operator1<CreateFunctionContextParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_572e5,
        PrintParameter:
            <Operator1<CreateFunctionContextParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_23916,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<CreateFunctionContextParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_55133(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CreateFunctionContextParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateFunctionContextParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CreateFunctionContextParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_4fca3(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CreateFunctionContextParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CreateFunctionContextParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_61cd6(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CreateFunctionContextParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CreateFunctionContextParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_23916(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CreateFunctionContextParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_572e5(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_23916(this, os, verbose);
    }
}

pub static Operator1_CreateGeneratorObjectParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<CreateGeneratorObjectParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        CreateGeneratorObjectParameters,
        compiler_OpEqualTo_686cf<CreateGeneratorObjectParameters>,
        compiler_OpHash_b52b5<CreateGeneratorObjectParameters>,
    > {
        destroy: <Operator1<CreateGeneratorObjectParameters>>::compiler_dtor_49d7d,
        delete: |p0| unsafe {
            <Operator1<CreateGeneratorObjectParameters>>::compiler_dtor_49d7d(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CreateGeneratorObjectParameters>>());
        },
        Equals: <Operator1<CreateGeneratorObjectParameters>>::compiler_Equals_Operator_ptr_const_d067a,
        HashCode: <Operator1<CreateGeneratorObjectParameters>>::compiler_HashCode_const_463e7,
        PrintToImpl:
            <Operator1<CreateGeneratorObjectParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d373c,
        PrintParameter:
            <Operator1<CreateGeneratorObjectParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_7625c,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<CreateGeneratorObjectParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_49d7d(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CreateGeneratorObjectParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateGeneratorObjectParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CreateGeneratorObjectParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_d067a(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CreateGeneratorObjectParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CreateGeneratorObjectParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_463e7(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CreateGeneratorObjectParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CreateGeneratorObjectParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_7625c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CreateGeneratorObjectParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d373c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_7625c(this, os, verbose);
    }
}

pub static Operator1_CreateLiteralParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<CreateLiteralParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        CreateLiteralParameters,
        compiler_OpEqualTo_686cf<CreateLiteralParameters>,
        compiler_OpHash_b52b5<CreateLiteralParameters>,
    > {
        destroy: <Operator1<CreateLiteralParameters>>::compiler_dtor_d7448,
        delete: |p0| unsafe {
            <Operator1<CreateLiteralParameters>>::compiler_dtor_d7448(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<CreateLiteralParameters>>());
        },
        Equals: <Operator1<CreateLiteralParameters>>::compiler_Equals_Operator_ptr_const_63550,
        HashCode: <Operator1<CreateLiteralParameters>>::compiler_HashCode_const_25180,
        PrintToImpl: <Operator1<CreateLiteralParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_4b5b5,
        PrintParameter:
            <Operator1<CreateLiteralParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_55393,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<CreateLiteralParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_d7448(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_CreateLiteralParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateLiteralParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_CreateLiteralParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_63550(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<CreateLiteralParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_CreateLiteralParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_25180(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<CreateLiteralParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_CreateLiteralParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_55393(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CreateLiteralParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_4b5b5(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_55393(this, os, verbose);
    }
}

pub static Operator1_DefineNamedOwnPropertyParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<DefineNamedOwnPropertyParameters>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: Operator1_vtable::<DefineNamedOwnPropertyParameters, compiler_OpEqualTo_686cf<DefineNamedOwnPropertyParameters>, compiler_OpHash_b52b5<DefineNamedOwnPropertyParameters>> { destroy: <Operator1<DefineNamedOwnPropertyParameters>>::compiler_dtor_ca459, delete: |p0| unsafe {
        <Operator1<DefineNamedOwnPropertyParameters>>::compiler_dtor_ca459(p0);
        ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<DefineNamedOwnPropertyParameters>>());
    }, Equals: <Operator1<DefineNamedOwnPropertyParameters>>::compiler_Equals_Operator_ptr_const_52d2a, HashCode: <Operator1<DefineNamedOwnPropertyParameters>>::compiler_HashCode_const_81975, PrintToImpl: <Operator1<DefineNamedOwnPropertyParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_98811, PrintParameter: <Operator1<DefineNamedOwnPropertyParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_3ca27, _of: std::marker::PhantomData } },
));

impl Operator1<DefineNamedOwnPropertyParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_ca459(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_DefineNamedOwnPropertyParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: DefineNamedOwnPropertyParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_DefineNamedOwnPropertyParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_52d2a(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<DefineNamedOwnPropertyParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_DefineNamedOwnPropertyParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_81975(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<DefineNamedOwnPropertyParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_DefineNamedOwnPropertyParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_3ca27(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_DefineNamedOwnPropertyParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_98811(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_3ca27(this, os, verbose);
    }
}

pub static Operator1_DeoptimizeParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<DeoptimizeParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            DeoptimizeParameters,
            compiler_OpEqualTo_686cf<DeoptimizeParameters>,
            compiler_OpHash_b52b5<DeoptimizeParameters>,
        > {
            destroy: <Operator1<DeoptimizeParameters>>::compiler_dtor_cdbfd,
            delete: |p0| unsafe {
                <Operator1<DeoptimizeParameters>>::compiler_dtor_cdbfd(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<DeoptimizeParameters>>());
            },
            Equals: <Operator1<DeoptimizeParameters>>::compiler_Equals_Operator_ptr_const_b7bfa,
            HashCode: <Operator1<DeoptimizeParameters>>::compiler_HashCode_const_34d9b,
            PrintToImpl: <Operator1<DeoptimizeParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019,
            PrintParameter:
                <Operator1<DeoptimizeParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<DeoptimizeParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_cdbfd(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_DeoptimizeParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: DeoptimizeParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_DeoptimizeParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_b7bfa(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<DeoptimizeParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_DeoptimizeParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_34d9b(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<DeoptimizeParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_DeoptimizeParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_DeoptimizeParameters(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(this, os, verbose);
    }
}

pub static Operator1_ElementAccess_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<ElementAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            ElementAccess,
            compiler_OpEqualTo_686cf<ElementAccess>,
            compiler_OpHash_b52b5<ElementAccess>,
        > {
            destroy: <Operator1<ElementAccess>>::compiler_dtor_b1ca1,
            delete: |p0| unsafe {
                <Operator1<ElementAccess>>::compiler_dtor_b1ca1(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<ElementAccess>>());
            },
            Equals: <Operator1<ElementAccess>>::compiler_Equals_Operator_ptr_const_75403,
            HashCode: <Operator1<ElementAccess>>::compiler_HashCode_const_2dae0,
            PrintToImpl: <Operator1<ElementAccess>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5f8e9,
            PrintParameter: <Operator1<ElementAccess>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_90284,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<ElementAccess> {
    #[inline]
    pub unsafe fn compiler_dtor_b1ca1(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ElementAccess(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ElementAccess,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ElementAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_75403(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<ElementAccess> { _empty: 0, _of: std::marker::PhantomData }
            .call_ElementAccess_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_2dae0(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<ElementAccess> { _empty: 0, _of: std::marker::PhantomData }
                .call_ElementAccess_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_90284(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ElementAccess_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5f8e9(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_90284(this, os, verbose);
    }
}

pub static Operator1_ElementsTransition_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<ElementsTransition>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            ElementsTransition,
            compiler_OpEqualTo_686cf<ElementsTransition>,
            compiler_OpHash_b52b5<ElementsTransition>,
        > {
            destroy: <Operator1<ElementsTransition>>::compiler_dtor_35252,
            delete: |p0| unsafe {
                <Operator1<ElementsTransition>>::compiler_dtor_35252(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<ElementsTransition>>());
            },
            Equals: <Operator1<ElementsTransition>>::compiler_Equals_Operator_ptr_const_4ea1b,
            HashCode: <Operator1<ElementsTransition>>::compiler_HashCode_const_341e5,
            PrintToImpl: <Operator1<ElementsTransition>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_c60d0,
            PrintParameter:
                <Operator1<ElementsTransition>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_eb1e9,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<ElementsTransition> {
    #[inline]
    pub unsafe fn compiler_dtor_35252(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ElementsTransition(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ElementsTransition,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ElementsTransition_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_4ea1b(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<ElementsTransition> { _empty: 0, _of: std::marker::PhantomData }
            .call_ElementsTransition_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_341e5(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<ElementsTransition> { _empty: 0, _of: std::marker::PhantomData }
                .call_ElementsTransition_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_eb1e9(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ElementsTransition(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_c60d0(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_eb1e9(this, os, verbose);
    }
}

pub static Operator1_5b53_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<ElementsTransitionWithMultipleSources>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: Operator1_vtable::<ElementsTransitionWithMultipleSources, compiler_OpEqualTo_686cf<ElementsTransitionWithMultipleSources>, compiler_OpHash_b52b5<ElementsTransitionWithMultipleSources>> { destroy: <Operator1<ElementsTransitionWithMultipleSources>>::compiler_dtor_819d0, delete: |p0| unsafe {
        <Operator1<ElementsTransitionWithMultipleSources>>::compiler_dtor_819d0(p0);
        ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<ElementsTransitionWithMultipleSources>>());
    }, Equals: <Operator1<ElementsTransitionWithMultipleSources>>::compiler_Equals_Operator_ptr_const_90a3c, HashCode: <Operator1<ElementsTransitionWithMultipleSources>>::compiler_HashCode_const_bad42, PrintToImpl: <Operator1<ElementsTransitionWithMultipleSources>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e86a1, PrintParameter: <Operator1<ElementsTransitionWithMultipleSources>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_68c3c, _of: std::marker::PhantomData } },
));

impl Operator1<ElementsTransitionWithMultipleSources> {
    #[inline]
    pub unsafe fn compiler_dtor_819d0(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ElementsTransitionWithMultipleSources(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ElementsTransitionWithMultipleSources,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_5b53_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_90a3c(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<ElementsTransitionWithMultipleSources> { _empty: 0, _of: std::marker::PhantomData }
            .call_ElementsTransitionWithMultipleSources_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_bad42(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<ElementsTransitionWithMultipleSources> { _empty: 0, _of: std::marker::PhantomData }
                .call_ElementsTransitionWithMultipleSources_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_68c3c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ElementsTransitionWithMultipleSources(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e86a1(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_68c3c(this, os, verbose);
    }
}

pub static Operator1_EmbeddedHintParameter_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<EmbeddedHintParameter>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            EmbeddedHintParameter,
            compiler_OpEqualTo_686cf<EmbeddedHintParameter>,
            compiler_OpHash_b52b5<EmbeddedHintParameter>,
        > {
            destroy: <Operator1<EmbeddedHintParameter>>::compiler_dtor_b7651,
            delete: |p0| unsafe {
                <Operator1<EmbeddedHintParameter>>::compiler_dtor_b7651(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<EmbeddedHintParameter>>());
            },
            Equals: <Operator1<EmbeddedHintParameter>>::compiler_Equals_Operator_ptr_const_4a3bc,
            HashCode: <Operator1<EmbeddedHintParameter>>::compiler_HashCode_const_5988b,
            PrintToImpl:
                <Operator1<EmbeddedHintParameter>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_a0b37,
            PrintParameter:
                <Operator1<EmbeddedHintParameter>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_83186,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<EmbeddedHintParameter> {
    #[inline]
    pub unsafe fn compiler_dtor_b7651(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_EmbeddedHintParameter(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: EmbeddedHintParameter,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_EmbeddedHintParameter_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_4a3bc(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<EmbeddedHintParameter> { _empty: 0, _of: std::marker::PhantomData }
            .call_EmbeddedHintParameter_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_5988b(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<EmbeddedHintParameter> { _empty: 0, _of: std::marker::PhantomData }
                .call_EmbeddedHintParameter_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_83186(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_EmbeddedHintParameter_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_a0b37(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_83186(this, os, verbose);
    }
}

pub static Operator1_ExitMachineGraphParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<ExitMachineGraphParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        ExitMachineGraphParameters,
        compiler_OpEqualTo_686cf<ExitMachineGraphParameters>,
        compiler_OpHash_b52b5<ExitMachineGraphParameters>,
    > {
        destroy: <Operator1<ExitMachineGraphParameters>>::compiler_dtor_600c5,
        delete: |p0| unsafe {
            <Operator1<ExitMachineGraphParameters>>::compiler_dtor_600c5(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<ExitMachineGraphParameters>>());
        },
        Equals: <Operator1<ExitMachineGraphParameters>>::compiler_Equals_Operator_ptr_const_af7e7,
        HashCode: <Operator1<ExitMachineGraphParameters>>::compiler_HashCode_const_ce9d9,
        PrintToImpl:
            <Operator1<ExitMachineGraphParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_046f1,
        PrintParameter:
            <Operator1<ExitMachineGraphParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_fc0e7,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<ExitMachineGraphParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_600c5(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ExitMachineGraphParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ExitMachineGraphParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ExitMachineGraphParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_af7e7(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<ExitMachineGraphParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_ExitMachineGraphParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_ce9d9(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<ExitMachineGraphParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExitMachineGraphParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_fc0e7(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ExitMachineGraphParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_046f1(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_fc0e7(this, os, verbose);
    }
}

pub static Operator1_FastApiCallParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<FastApiCallParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            FastApiCallParameters,
            compiler_OpEqualTo_686cf<FastApiCallParameters>,
            compiler_OpHash_b52b5<FastApiCallParameters>,
        > {
            destroy: <Operator1<FastApiCallParameters>>::compiler_dtor_ee060,
            delete: |p0| unsafe {
                <Operator1<FastApiCallParameters>>::compiler_dtor_ee060(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<FastApiCallParameters>>());
            },
            Equals: <Operator1<FastApiCallParameters>>::compiler_Equals_Operator_ptr_const_7054d,
            HashCode: <Operator1<FastApiCallParameters>>::compiler_HashCode_const_40ee1,
            PrintToImpl:
                <Operator1<FastApiCallParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_17e47,
            PrintParameter:
                <Operator1<FastApiCallParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_341bb,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<FastApiCallParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_ee060(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_FastApiCallParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: FastApiCallParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_FastApiCallParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_7054d(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<FastApiCallParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_FastApiCallParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_40ee1(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<FastApiCallParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_FastApiCallParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_341bb(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_FastApiCallParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_17e47(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_341bb(this, os, verbose);
    }
}

pub static Operator1_FeedbackParameter_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<FeedbackParameter>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            FeedbackParameter,
            compiler_OpEqualTo_686cf<FeedbackParameter>,
            compiler_OpHash_b52b5<FeedbackParameter>,
        > {
            destroy: <Operator1<FeedbackParameter>>::compiler_dtor_a211e,
            delete: |p0| unsafe {
                <Operator1<FeedbackParameter>>::compiler_dtor_a211e(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<FeedbackParameter>>());
            },
            Equals: <Operator1<FeedbackParameter>>::compiler_Equals_Operator_ptr_const_b1ad0,
            HashCode: <Operator1<FeedbackParameter>>::compiler_HashCode_const_19f7a,
            PrintToImpl: <Operator1<FeedbackParameter>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_27925,
            PrintParameter:
                <Operator1<FeedbackParameter>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_08ead,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<FeedbackParameter> {
    #[inline]
    pub unsafe fn compiler_dtor_a211e(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_FeedbackParameter(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: FeedbackParameter,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_FeedbackParameter_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_b1ad0(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<FeedbackParameter> { _empty: 0, _of: std::marker::PhantomData }
            .call_FeedbackParameter_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_19f7a(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<FeedbackParameter> { _empty: 0, _of: std::marker::PhantomData }
                .call_FeedbackParameter_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_08ead(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_FeedbackParameter_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_27925(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_08ead(this, os, verbose);
    }
}

pub static Operator1_FeedbackSource_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<FeedbackSource>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            FeedbackSource,
            compiler_OpEqualTo_686cf<FeedbackSource>,
            compiler_OpHash_b52b5<FeedbackSource>,
        > {
            destroy: <Operator1<FeedbackSource>>::compiler_dtor_a1eb1,
            delete: |p0| unsafe {
                <Operator1<FeedbackSource>>::compiler_dtor_a1eb1(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<FeedbackSource>>());
            },
            Equals: <Operator1<FeedbackSource>>::compiler_Equals_Operator_ptr_const_36fd0,
            HashCode: <Operator1<FeedbackSource>>::compiler_HashCode_const_db0bd,
            PrintToImpl: <Operator1<FeedbackSource>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_a8ccd,
            PrintParameter: <Operator1<FeedbackSource>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_47f3f,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<FeedbackSource> {
    #[inline]
    pub unsafe fn compiler_dtor_a1eb1(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_FeedbackSource(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: FeedbackSource,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_FeedbackSource_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_36fd0(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<FeedbackSource> { _empty: 0, _of: std::marker::PhantomData }
            .call_FeedbackSource_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_db0bd(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<FeedbackSource> { _empty: 0, _of: std::marker::PhantomData }
                .call_FeedbackSource_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_47f3f(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::feedback_source::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_a8ccd(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_47f3f(this, os, verbose);
    }
}

pub static Operator1_FieldAccess_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<FieldAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            FieldAccess,
            compiler_OpEqualTo_686cf<FieldAccess>,
            compiler_OpHash_b52b5<FieldAccess>,
        > {
            destroy: <Operator1<FieldAccess>>::compiler_dtor_28e15,
            delete: |p0| unsafe {
                <Operator1<FieldAccess>>::compiler_dtor_28e15(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<FieldAccess>>());
            },
            Equals: <Operator1<FieldAccess>>::compiler_Equals_Operator_ptr_const_150bd,
            HashCode: <Operator1<FieldAccess>>::compiler_HashCode_const_a5587,
            PrintToImpl: <Operator1<FieldAccess>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_b9da8,
            PrintParameter: <Operator1<FieldAccess>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_44322,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<FieldAccess> {
    #[inline]
    pub unsafe fn compiler_dtor_28e15(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_FieldAccess(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: FieldAccess,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_FieldAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_150bd(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<FieldAccess> { _empty: 0, _of: std::marker::PhantomData }
            .call_FieldAccess_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_a5587(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<FieldAccess> { _empty: 0, _of: std::marker::PhantomData }
                .call_FieldAccess_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_b9da8(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_44322(this, os, verbose);
    }
}

pub static Operator1_ForInParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<ForInParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            ForInParameters,
            compiler_OpEqualTo_686cf<ForInParameters>,
            compiler_OpHash_b52b5<ForInParameters>,
        > {
            destroy: <Operator1<ForInParameters>>::compiler_dtor_d55c9,
            delete: |p0| unsafe {
                <Operator1<ForInParameters>>::compiler_dtor_d55c9(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<ForInParameters>>());
            },
            Equals: <Operator1<ForInParameters>>::compiler_Equals_Operator_ptr_const_fa779,
            HashCode: <Operator1<ForInParameters>>::compiler_HashCode_const_cb68b,
            PrintToImpl: <Operator1<ForInParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_accf2,
            PrintParameter:
                <Operator1<ForInParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ec347,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<ForInParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_d55c9(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ForInParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ForInParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ForInParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_fa779(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<ForInParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_ForInParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_cb68b(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<ForInParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_ForInParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ec347(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ForInParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_accf2(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ec347(this, os, verbose);
    }
}

pub static Operator1_ForOfNextParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<ForOfNextParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            ForOfNextParameters,
            compiler_OpEqualTo_686cf<ForOfNextParameters>,
            compiler_OpHash_b52b5<ForOfNextParameters>,
        > {
            destroy: <Operator1<ForOfNextParameters>>::compiler_dtor_880e3,
            delete: |p0| unsafe {
                <Operator1<ForOfNextParameters>>::compiler_dtor_880e3(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<ForOfNextParameters>>());
            },
            Equals: <Operator1<ForOfNextParameters>>::compiler_Equals_Operator_ptr_const_30aba,
            HashCode: <Operator1<ForOfNextParameters>>::compiler_HashCode_const_ed71c,
            PrintToImpl: <Operator1<ForOfNextParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_4bd01,
            PrintParameter:
                <Operator1<ForOfNextParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_8ac01,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<ForOfNextParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_880e3(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ForOfNextParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ForOfNextParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ForOfNextParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_30aba(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<ForOfNextParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_ForOfNextParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_ed71c(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<ForOfNextParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_ForOfNextParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_8ac01(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ForOfNextParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_4bd01(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_8ac01(this, os, verbose);
    }
}

pub static Operator1_FrameStateInfo_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<FrameStateInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            FrameStateInfo,
            compiler_OpEqualTo_686cf<FrameStateInfo>,
            compiler_OpHash_b52b5<FrameStateInfo>,
        > {
            destroy: <Operator1<FrameStateInfo>>::compiler_dtor_5642d,
            delete: |p0| unsafe {
                <Operator1<FrameStateInfo>>::compiler_dtor_5642d(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<FrameStateInfo>>());
            },
            Equals: <Operator1<FrameStateInfo>>::compiler_Equals_Operator_ptr_const_3c3d5,
            HashCode: <Operator1<FrameStateInfo>>::compiler_HashCode_const_1e83c,
            PrintToImpl: <Operator1<FrameStateInfo>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_789d0,
            PrintParameter: <Operator1<FrameStateInfo>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_4f3f7,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<FrameStateInfo> {
    #[inline]
    pub unsafe fn compiler_dtor_5642d(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_FrameStateInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: FrameStateInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_FrameStateInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_3c3d5(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<FrameStateInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call_FrameStateInfo_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_1e83c(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<FrameStateInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_FrameStateInfo_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_4f3f7(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_FrameStateInfo_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_789d0(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_4f3f7(this, os, verbose);
    }
}

pub static Operator1_GetIteratorParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<GetIteratorParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            GetIteratorParameters,
            compiler_OpEqualTo_686cf<GetIteratorParameters>,
            compiler_OpHash_b52b5<GetIteratorParameters>,
        > {
            destroy: <Operator1<GetIteratorParameters>>::compiler_dtor_e7744,
            delete: |p0| unsafe {
                <Operator1<GetIteratorParameters>>::compiler_dtor_e7744(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<GetIteratorParameters>>());
            },
            Equals: <Operator1<GetIteratorParameters>>::compiler_Equals_Operator_ptr_const_280ff,
            HashCode: <Operator1<GetIteratorParameters>>::compiler_HashCode_const_d87c1,
            PrintToImpl:
                <Operator1<GetIteratorParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d3034,
            PrintParameter:
                <Operator1<GetIteratorParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_27f75,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<GetIteratorParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_e7744(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_GetIteratorParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: GetIteratorParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_GetIteratorParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_280ff(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<GetIteratorParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_GetIteratorParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_d87c1(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<GetIteratorParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_GetIteratorParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_27f75(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_GetIteratorParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d3034(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_27f75(this, os, verbose);
    }
}

pub static Operator1_GetTemplateObjectParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<GetTemplateObjectParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        GetTemplateObjectParameters,
        compiler_OpEqualTo_686cf<GetTemplateObjectParameters>,
        compiler_OpHash_b52b5<GetTemplateObjectParameters>,
    > {
        destroy: <Operator1<GetTemplateObjectParameters>>::compiler_dtor_e1529,
        delete: |p0| unsafe {
            <Operator1<GetTemplateObjectParameters>>::compiler_dtor_e1529(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<GetTemplateObjectParameters>>());
        },
        Equals: <Operator1<GetTemplateObjectParameters>>::compiler_Equals_Operator_ptr_const_d7263,
        HashCode: <Operator1<GetTemplateObjectParameters>>::compiler_HashCode_const_8a4eb,
        PrintToImpl:
            <Operator1<GetTemplateObjectParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_827b5,
        PrintParameter:
            <Operator1<GetTemplateObjectParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_69ab2,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<GetTemplateObjectParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_e1529(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_GetTemplateObjectParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: GetTemplateObjectParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_GetTemplateObjectParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_d7263(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<GetTemplateObjectParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_GetTemplateObjectParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_8a4eb(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<GetTemplateObjectParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_GetTemplateObjectParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_69ab2(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_GetTemplateObjectParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_827b5(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_69ab2(this, os, verbose);
    }
}

pub static Operator1_GrowFastElementsParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<GrowFastElementsParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        GrowFastElementsParameters,
        compiler_OpEqualTo_686cf<GrowFastElementsParameters>,
        compiler_OpHash_b52b5<GrowFastElementsParameters>,
    > {
        destroy: <Operator1<GrowFastElementsParameters>>::compiler_dtor_7fc4a,
        delete: |p0| unsafe {
            <Operator1<GrowFastElementsParameters>>::compiler_dtor_7fc4a(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<GrowFastElementsParameters>>());
        },
        Equals: <Operator1<GrowFastElementsParameters>>::compiler_Equals_Operator_ptr_const_1cf7b,
        HashCode: <Operator1<GrowFastElementsParameters>>::compiler_HashCode_const_8f51f,
        PrintToImpl:
            <Operator1<GrowFastElementsParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5b8c4,
        PrintParameter:
            <Operator1<GrowFastElementsParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_40766,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<GrowFastElementsParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_7fc4a(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_GrowFastElementsParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: GrowFastElementsParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_GrowFastElementsParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_1cf7b(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<GrowFastElementsParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_GrowFastElementsParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_8f51f(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<GrowFastElementsParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_GrowFastElementsParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_40766(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_GrowFastElementsParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5b8c4(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_40766(this, os, verbose);
    }
}

pub static Operator1_IfValueParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<IfValueParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            IfValueParameters,
            compiler_OpEqualTo_686cf<IfValueParameters>,
            compiler_OpHash_b52b5<IfValueParameters>,
        > {
            destroy: <Operator1<IfValueParameters>>::compiler_dtor_0a39d,
            delete: |p0| unsafe {
                <Operator1<IfValueParameters>>::compiler_dtor_0a39d(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<IfValueParameters>>());
            },
            Equals: <Operator1<IfValueParameters>>::compiler_Equals_Operator_ptr_const_65124,
            HashCode: <Operator1<IfValueParameters>>::compiler_HashCode_const_4c55d,
            PrintToImpl: <Operator1<IfValueParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e1727,
            PrintParameter:
                <Operator1<IfValueParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_62bcd,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<IfValueParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_0a39d(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_IfValueParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: IfValueParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_IfValueParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_65124(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<IfValueParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_IfValueParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_4c55d(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<IfValueParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_IfValueParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_62bcd(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_IfValueParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e1727(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_62bcd(this, os, verbose);
    }
}

pub static Operator1_JSWasmCallParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<JSWasmCallParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            JSWasmCallParameters,
            compiler_OpEqualTo_686cf<JSWasmCallParameters>,
            compiler_OpHash_b52b5<JSWasmCallParameters>,
        > {
            destroy: <Operator1<JSWasmCallParameters>>::compiler_dtor_d1227,
            delete: |p0| unsafe {
                <Operator1<JSWasmCallParameters>>::compiler_dtor_d1227(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<JSWasmCallParameters>>());
            },
            Equals: <Operator1<JSWasmCallParameters>>::compiler_Equals_Operator_ptr_const_5faa2,
            HashCode: <Operator1<JSWasmCallParameters>>::compiler_HashCode_const_5d4af,
            PrintToImpl: <Operator1<JSWasmCallParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_4f5d6,
            PrintParameter:
                <Operator1<JSWasmCallParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_c7421,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<JSWasmCallParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_d1227(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_JSWasmCallParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: JSWasmCallParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_JSWasmCallParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_5faa2(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<JSWasmCallParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_JSWasmCallParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_5d4af(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<JSWasmCallParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_JSWasmCallParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_c7421(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_JSWasmCallParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_4f5d6(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_c7421(this, os, verbose);
    }
}

pub static Operator1_LoadDictionaryFieldParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<LoadDictionaryFieldParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        LoadDictionaryFieldParameters,
        compiler_OpEqualTo_686cf<LoadDictionaryFieldParameters>,
        compiler_OpHash_b52b5<LoadDictionaryFieldParameters>,
    > {
        destroy: <Operator1<LoadDictionaryFieldParameters>>::compiler_dtor_818e0,
        delete: |p0| unsafe {
            <Operator1<LoadDictionaryFieldParameters>>::compiler_dtor_818e0(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<LoadDictionaryFieldParameters>>());
        },
        Equals: <Operator1<LoadDictionaryFieldParameters>>::compiler_Equals_Operator_ptr_const_cc5c6,
        HashCode: <Operator1<LoadDictionaryFieldParameters>>::compiler_HashCode_const_f97f5,
        PrintToImpl:
            <Operator1<LoadDictionaryFieldParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_bab49,
        PrintParameter:
            <Operator1<LoadDictionaryFieldParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_524fe,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<LoadDictionaryFieldParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_818e0(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_LoadDictionaryFieldParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: LoadDictionaryFieldParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_LoadDictionaryFieldParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_cc5c6(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<LoadDictionaryFieldParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_LoadDictionaryFieldParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_f97f5(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<LoadDictionaryFieldParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_LoadDictionaryFieldParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_524fe(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_LoadDictionaryFieldParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_bab49(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_524fe(this, os, verbose);
    }
}

pub static Operator1_LoadGlobalParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<LoadGlobalParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            LoadGlobalParameters,
            compiler_OpEqualTo_686cf<LoadGlobalParameters>,
            compiler_OpHash_b52b5<LoadGlobalParameters>,
        > {
            destroy: <Operator1<LoadGlobalParameters>>::compiler_dtor_b3d34,
            delete: |p0| unsafe {
                <Operator1<LoadGlobalParameters>>::compiler_dtor_b3d34(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<LoadGlobalParameters>>());
            },
            Equals: <Operator1<LoadGlobalParameters>>::compiler_Equals_Operator_ptr_const_a9db9,
            HashCode: <Operator1<LoadGlobalParameters>>::compiler_HashCode_const_7cf27,
            PrintToImpl: <Operator1<LoadGlobalParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_60ca5,
            PrintParameter:
                <Operator1<LoadGlobalParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_3cc04,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<LoadGlobalParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_b3d34(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_LoadGlobalParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: LoadGlobalParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_LoadGlobalParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_a9db9(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<LoadGlobalParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_LoadGlobalParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_7cf27(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<LoadGlobalParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_LoadGlobalParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_3cc04(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_LoadGlobalParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_60ca5(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_3cc04(this, os, verbose);
    }
}

pub static Operator1_LoadLaneParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<LoadLaneParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            LoadLaneParameters,
            compiler_OpEqualTo_686cf<LoadLaneParameters>,
            compiler_OpHash_b52b5<LoadLaneParameters>,
        > {
            destroy: <Operator1<LoadLaneParameters>>::compiler_dtor_c685a,
            delete: |p0| unsafe {
                <Operator1<LoadLaneParameters>>::compiler_dtor_c685a(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<LoadLaneParameters>>());
            },
            Equals: <Operator1<LoadLaneParameters>>::compiler_Equals_Operator_ptr_const_75ec6,
            HashCode: <Operator1<LoadLaneParameters>>::compiler_HashCode_const_8899c,
            PrintToImpl: <Operator1<LoadLaneParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_fd800,
            PrintParameter:
                <Operator1<LoadLaneParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2bcbd,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<LoadLaneParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_c685a(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_LoadLaneParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: LoadLaneParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_LoadLaneParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_75ec6(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<LoadLaneParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_LoadLaneParameters_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_8899c(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<LoadLaneParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_LoadLaneParameters_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2bcbd(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_LoadLaneParameters(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_fd800(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2bcbd(this, os, verbose);
    }
}

pub static Operator1_LoadTransformParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<LoadTransformParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        LoadTransformParameters,
        compiler_OpEqualTo_686cf<LoadTransformParameters>,
        compiler_OpHash_b52b5<LoadTransformParameters>,
    > {
        destroy: <Operator1<LoadTransformParameters>>::compiler_dtor_756e0,
        delete: |p0| unsafe {
            <Operator1<LoadTransformParameters>>::compiler_dtor_756e0(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<LoadTransformParameters>>());
        },
        Equals: <Operator1<LoadTransformParameters>>::compiler_Equals_Operator_ptr_const_936d0,
        HashCode: <Operator1<LoadTransformParameters>>::compiler_HashCode_const_65246,
        PrintToImpl: <Operator1<LoadTransformParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_3733d,
        PrintParameter:
            <Operator1<LoadTransformParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_211cf,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<LoadTransformParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_756e0(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_LoadTransformParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: LoadTransformParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_LoadTransformParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_936d0(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<LoadTransformParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_LoadTransformParameters_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_65246(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<LoadTransformParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_LoadTransformParameters_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_211cf(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_LoadTransformParameters(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_3733d(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_211cf(this, os, verbose);
    }
}

pub static Operator1_LoadTrustedPointerParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<LoadTrustedPointerParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        LoadTrustedPointerParameters,
        compiler_OpEqualTo_686cf<LoadTrustedPointerParameters>,
        compiler_OpHash_b52b5<LoadTrustedPointerParameters>,
    > {
        destroy: <Operator1<LoadTrustedPointerParameters>>::compiler_dtor_228b3,
        delete: |p0| unsafe {
            <Operator1<LoadTrustedPointerParameters>>::compiler_dtor_228b3(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<LoadTrustedPointerParameters>>());
        },
        Equals: <Operator1<LoadTrustedPointerParameters>>::compiler_Equals_Operator_ptr_const_39a66,
        HashCode: <Operator1<LoadTrustedPointerParameters>>::compiler_HashCode_const_06820,
        PrintToImpl:
            <Operator1<LoadTrustedPointerParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_1a517,
        PrintParameter:
            <Operator1<LoadTrustedPointerParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cbc10,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<LoadTrustedPointerParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_228b3(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_LoadTrustedPointerParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: LoadTrustedPointerParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_LoadTrustedPointerParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_39a66(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<LoadTrustedPointerParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_LoadTrustedPointerParameters_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_06820(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<LoadTrustedPointerParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_LoadTrustedPointerParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cbc10(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_LoadTrustedPointerParameters(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_1a517(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cbc10(this, os, verbose);
    }
}

pub static Operator1_NamedAccess_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<NamedAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            NamedAccess,
            compiler_OpEqualTo_686cf<NamedAccess>,
            compiler_OpHash_b52b5<NamedAccess>,
        > {
            destroy: <Operator1<NamedAccess>>::compiler_dtor_d0ff4,
            delete: |p0| unsafe {
                <Operator1<NamedAccess>>::compiler_dtor_d0ff4(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<NamedAccess>>());
            },
            Equals: <Operator1<NamedAccess>>::compiler_Equals_Operator_ptr_const_28f16,
            HashCode: <Operator1<NamedAccess>>::compiler_HashCode_const_c4323,
            PrintToImpl: <Operator1<NamedAccess>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_da9a6,
            PrintParameter: <Operator1<NamedAccess>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_439c2,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<NamedAccess> {
    #[inline]
    pub unsafe fn compiler_dtor_d0ff4(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_NamedAccess(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: NamedAccess,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_NamedAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_28f16(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<NamedAccess> { _empty: 0, _of: std::marker::PhantomData }
            .call_NamedAccess_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_c4323(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<NamedAccess> { _empty: 0, _of: std::marker::PhantomData }
                .call_NamedAccess_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_439c2(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_NamedAccess_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_da9a6(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_439c2(this, os, verbose);
    }
}

pub static Operator1_NewArgumentsElementsParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<NewArgumentsElementsParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        NewArgumentsElementsParameters,
        compiler_OpEqualTo_686cf<NewArgumentsElementsParameters>,
        compiler_OpHash_b52b5<NewArgumentsElementsParameters>,
    > {
        destroy: <Operator1<NewArgumentsElementsParameters>>::compiler_dtor_37a2f,
        delete: |p0| unsafe {
            <Operator1<NewArgumentsElementsParameters>>::compiler_dtor_37a2f(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<NewArgumentsElementsParameters>>());
        },
        Equals: <Operator1<NewArgumentsElementsParameters>>::compiler_Equals_Operator_ptr_const_d5b16,
        HashCode: <Operator1<NewArgumentsElementsParameters>>::compiler_HashCode_const_9e393,
        PrintToImpl:
            <Operator1<NewArgumentsElementsParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_ed404,
        PrintParameter:
            <Operator1<NewArgumentsElementsParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_b0de4,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<NewArgumentsElementsParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_37a2f(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_NewArgumentsElementsParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: NewArgumentsElementsParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_NewArgumentsElementsParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_d5b16(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<NewArgumentsElementsParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_NewArgumentsElementsParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_9e393(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<NewArgumentsElementsParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_NewArgumentsElementsParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_b0de4(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_NewArgumentsElementsParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_ed404(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_b0de4(this, os, verbose);
    }
}

pub static Operator1_NumberOperationHint_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<u8, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>> {
            destroy: <Operator1<u8>>::compiler_dtor_39efe,
            delete: |p0| unsafe {
                <Operator1<u8>>::compiler_dtor_39efe(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<u8>>());
            },
            Equals: <Operator1<u8>>::compiler_Equals_Operator_ptr_const_4d789,
            HashCode: <Operator1<u8>>::compiler_HashCode_const_71316,
            PrintToImpl: <Operator1<u8>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d9279,
            PrintParameter: <Operator1<u8>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_4d8bf,
            _of: std::marker::PhantomData,
        },
    },));

pub static Operator1_NumberOperationParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<NumberOperationParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        NumberOperationParameters,
        compiler_OpEqualTo_686cf<NumberOperationParameters>,
        compiler_OpHash_b52b5<NumberOperationParameters>,
    > {
        destroy: <Operator1<NumberOperationParameters>>::compiler_dtor_35648,
        delete: |p0| unsafe {
            <Operator1<NumberOperationParameters>>::compiler_dtor_35648(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<NumberOperationParameters>>());
        },
        Equals: <Operator1<NumberOperationParameters>>::compiler_Equals_Operator_ptr_const_2ceed,
        HashCode: <Operator1<NumberOperationParameters>>::compiler_HashCode_const_6dfb3,
        PrintToImpl:
            <Operator1<NumberOperationParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_20073,
        PrintParameter:
            <Operator1<NumberOperationParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_9a1d1,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<NumberOperationParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_35648(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_NumberOperationParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: NumberOperationParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_NumberOperationParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_2ceed(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<NumberOperationParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_NumberOperationParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_6dfb3(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<NumberOperationParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_NumberOperationParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_9a1d1(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_NumberOperationParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_20073(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_9a1d1(this, os, verbose);
    }
}

pub static Operator1_ObjectAccess_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<ObjectAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            ObjectAccess,
            compiler_OpEqualTo_686cf<ObjectAccess>,
            compiler_OpHash_b52b5<ObjectAccess>,
        > {
            destroy: <Operator1<ObjectAccess>>::compiler_dtor_9c688,
            delete: |p0| unsafe {
                <Operator1<ObjectAccess>>::compiler_dtor_9c688(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<ObjectAccess>>());
            },
            Equals: <Operator1<ObjectAccess>>::compiler_Equals_Operator_ptr_const_8fe59,
            HashCode: <Operator1<ObjectAccess>>::compiler_HashCode_const_a7137,
            PrintToImpl: <Operator1<ObjectAccess>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_7058a,
            PrintParameter: <Operator1<ObjectAccess>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_55051,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<ObjectAccess> {
    #[inline]
    pub unsafe fn compiler_dtor_9c688(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ObjectAccess(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ObjectAccess,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ObjectAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_8fe59(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<ObjectAccess> { _empty: 0, _of: std::marker::PhantomData }
            .call_ObjectAccess_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_a7137(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<ObjectAccess> { _empty: 0, _of: std::marker::PhantomData }
                .call_ObjectAccess_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_55051(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ObjectAccess_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_7058a(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_55051(this, os, verbose);
    }
}

pub static Operator1_ObjectStateInfo_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<ObjectStateInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            ObjectStateInfo,
            compiler_OpEqualTo_686cf<ObjectStateInfo>,
            compiler_OpHash_b52b5<ObjectStateInfo>,
        > {
            destroy: <Operator1<ObjectStateInfo>>::compiler_dtor_f872f,
            delete: |p0| unsafe {
                <Operator1<ObjectStateInfo>>::compiler_dtor_f872f(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<ObjectStateInfo>>());
            },
            Equals: <Operator1<ObjectStateInfo>>::compiler_Equals_Operator_ptr_const_a9287,
            HashCode: <Operator1<ObjectStateInfo>>::compiler_HashCode_const_cab4e,
            PrintToImpl: <Operator1<ObjectStateInfo>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_ff29f,
            PrintParameter:
                <Operator1<ObjectStateInfo>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_e12ac,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<ObjectStateInfo> {
    #[inline]
    pub unsafe fn compiler_dtor_f872f(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ObjectStateInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ObjectStateInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ObjectStateInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_a9287(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<ObjectStateInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call_ObjectStateInfo_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_cab4e(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<ObjectStateInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_ObjectStateInfo_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_e12ac(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ObjectStateInfo_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_ff29f(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_e12ac(this, os, verbose);
    }
}

pub static Operator1_ParameterInfo_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<ParameterInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            ParameterInfo,
            compiler_OpEqualTo_686cf<ParameterInfo>,
            compiler_OpHash_b52b5<ParameterInfo>,
        > {
            destroy: <Operator1<ParameterInfo>>::compiler_dtor_05981,
            delete: |p0| unsafe {
                <Operator1<ParameterInfo>>::compiler_dtor_05981(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<ParameterInfo>>());
            },
            Equals: <Operator1<ParameterInfo>>::compiler_Equals_Operator_ptr_const_78065,
            HashCode: <Operator1<ParameterInfo>>::compiler_HashCode_const_647d6,
            PrintToImpl: <Operator1<ParameterInfo>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_06d5b,
            PrintParameter: <Operator1<ParameterInfo>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_595ac,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<ParameterInfo> {
    #[inline]
    pub unsafe fn compiler_dtor_05981(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ParameterInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ParameterInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ParameterInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_78065(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<ParameterInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call_ParameterInfo_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_647d6(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<ParameterInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_ParameterInfo_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_595ac(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ParameterInfo_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_06d5b(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_595ac(this, os, verbose);
    }
}

pub static Operator1_PropertyAccess_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<PropertyAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            PropertyAccess,
            compiler_OpEqualTo_686cf<PropertyAccess>,
            compiler_OpHash_b52b5<PropertyAccess>,
        > {
            destroy: <Operator1<PropertyAccess>>::compiler_dtor_e1122,
            delete: |p0| unsafe {
                <Operator1<PropertyAccess>>::compiler_dtor_e1122(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<PropertyAccess>>());
            },
            Equals: <Operator1<PropertyAccess>>::compiler_Equals_Operator_ptr_const_48955,
            HashCode: <Operator1<PropertyAccess>>::compiler_HashCode_const_5c9e8,
            PrintToImpl: <Operator1<PropertyAccess>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_0423d,
            PrintParameter: <Operator1<PropertyAccess>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_3130a,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<PropertyAccess> {
    #[inline]
    pub unsafe fn compiler_dtor_e1122(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_PropertyAccess(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: PropertyAccess,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_PropertyAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_48955(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<PropertyAccess> { _empty: 0, _of: std::marker::PhantomData }
            .call_PropertyAccess_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_5c9e8(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<PropertyAccess> { _empty: 0, _of: std::marker::PhantomData }
                .call_PropertyAccess_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_3130a(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_PropertyAccess_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_0423d(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_3130a(this, os, verbose);
    }
}

pub static Operator1_RegionObservability_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<u8, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>> {
            destroy: <Operator1<u8>>::compiler_dtor_4d66d,
            delete: |p0| unsafe {
                <Operator1<u8>>::compiler_dtor_4d66d(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<u8>>());
            },
            Equals: <Operator1<u8>>::compiler_Equals_Operator_ptr_const_846f2,
            HashCode: <Operator1<u8>>::compiler_HashCode_const_cc3f2,
            PrintToImpl: <Operator1<u8>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_99749,
            PrintParameter: <Operator1<u8>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_4f34a,
            _of: std::marker::PhantomData,
        },
    },));

pub static Operator1_RelocatablePtrConstantInfo_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<RelocatablePtrConstantInfo>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        RelocatablePtrConstantInfo,
        compiler_OpEqualTo_686cf<RelocatablePtrConstantInfo>,
        compiler_OpHash_b52b5<RelocatablePtrConstantInfo>,
    > {
        destroy: <Operator1<RelocatablePtrConstantInfo>>::compiler_dtor_b7fcf,
        delete: |p0| unsafe {
            <Operator1<RelocatablePtrConstantInfo>>::compiler_dtor_b7fcf(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<RelocatablePtrConstantInfo>>());
        },
        Equals: <Operator1<RelocatablePtrConstantInfo>>::compiler_Equals_Operator_ptr_const_80eef,
        HashCode: <Operator1<RelocatablePtrConstantInfo>>::compiler_HashCode_const_34533,
        PrintToImpl:
            <Operator1<RelocatablePtrConstantInfo>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_02163,
        PrintParameter:
            <Operator1<RelocatablePtrConstantInfo>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ccb6b,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<RelocatablePtrConstantInfo> {
    #[inline]
    pub unsafe fn compiler_dtor_b7fcf(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_RelocatablePtrConstantInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: RelocatablePtrConstantInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_RelocatablePtrConstantInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_80eef(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<RelocatablePtrConstantInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call_RelocatablePtrConstantInfo_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_34533(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<RelocatablePtrConstantInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_RelocatablePtrConstantInfo_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ccb6b(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_RelocatablePtrConstantInfo_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_02163(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ccb6b(this, os, verbose);
    }
}

pub static Operator1_SLVerifierHintParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<SLVerifierHintParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        SLVerifierHintParameters,
        compiler_OpEqualTo_686cf<SLVerifierHintParameters>,
        compiler_OpHash_b52b5<SLVerifierHintParameters>,
    > {
        destroy: <Operator1<SLVerifierHintParameters>>::compiler_dtor_7d078,
        delete: |p0| unsafe {
            <Operator1<SLVerifierHintParameters>>::compiler_dtor_7d078(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<SLVerifierHintParameters>>());
        },
        Equals: <Operator1<SLVerifierHintParameters>>::compiler_Equals_Operator_ptr_const_78023,
        HashCode: <Operator1<SLVerifierHintParameters>>::compiler_HashCode_const_fb9f4,
        PrintToImpl: <Operator1<SLVerifierHintParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_6bb9a,
        PrintParameter:
            <Operator1<SLVerifierHintParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_072a6,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<SLVerifierHintParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_7d078(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_SLVerifierHintParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SLVerifierHintParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_SLVerifierHintParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_78023(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<SLVerifierHintParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_SLVerifierHintParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_fb9f4(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<SLVerifierHintParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_SLVerifierHintParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_072a6(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_SLVerifierHintParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_6bb9a(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_072a6(this, os, verbose);
    }
}

pub static Operator1_ScopeInfoRef_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<ScopeInfoRef>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            ScopeInfoRef,
            compiler_OpEqualTo_686cf<ScopeInfoRef>,
            compiler_OpHash_b52b5<ScopeInfoRef>,
        > {
            destroy: <Operator1<ScopeInfoRef>>::compiler_dtor_1941f,
            delete: |p0| unsafe {
                <Operator1<ScopeInfoRef>>::compiler_dtor_1941f(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<ScopeInfoRef>>());
            },
            Equals: <Operator1<ScopeInfoRef>>::compiler_Equals_Operator_ptr_const_374ff,
            HashCode: <Operator1<ScopeInfoRef>>::compiler_HashCode_const_17fad,
            PrintToImpl: <Operator1<ScopeInfoRef>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_ecf37,
            PrintParameter: <Operator1<ScopeInfoRef>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_847fc,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<ScopeInfoRef> {
    #[inline]
    pub unsafe fn compiler_dtor_1941f(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ScopeInfoRef(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ScopeInfoRef,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ScopeInfoRef_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_374ff(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<ScopeInfoRef> { _empty: 0, _of: std::marker::PhantomData }
            .call_ScopeInfoRef_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_17fad(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<ScopeInfoRef> { _empty: 0, _of: std::marker::PhantomData }
                .call_ScopeInfoRef_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_847fc(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::js_operator::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_ecf37(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_847fc(this, os, verbose);
    }
}

pub static Operator1_SelectParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<SelectParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            SelectParameters,
            compiler_OpEqualTo_686cf<SelectParameters>,
            compiler_OpHash_b52b5<SelectParameters>,
        > {
            destroy: <Operator1<SelectParameters>>::compiler_dtor_bd793,
            delete: |p0| unsafe {
                <Operator1<SelectParameters>>::compiler_dtor_bd793(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<SelectParameters>>());
            },
            Equals: <Operator1<SelectParameters>>::compiler_Equals_Operator_ptr_const_38c30,
            HashCode: <Operator1<SelectParameters>>::compiler_HashCode_const_228fd,
            PrintToImpl: <Operator1<SelectParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_6a424,
            PrintParameter:
                <Operator1<SelectParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_d2036,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<SelectParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_bd793(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_SelectParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SelectParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_SelectParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_38c30(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<SelectParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_SelectParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_228fd(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<SelectParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_SelectParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_d2036(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_SelectParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_6a424(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_d2036(this, os, verbose);
    }
}

pub static Operator1_SetPrototypePropertiesParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<SetPrototypePropertiesParameters>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: Operator1_vtable::<SetPrototypePropertiesParameters, compiler_OpEqualTo_686cf<SetPrototypePropertiesParameters>, compiler_OpHash_b52b5<SetPrototypePropertiesParameters>> { destroy: <Operator1<SetPrototypePropertiesParameters>>::compiler_dtor_6c470, delete: |p0| unsafe {
        <Operator1<SetPrototypePropertiesParameters>>::compiler_dtor_6c470(p0);
        ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<SetPrototypePropertiesParameters>>());
    }, Equals: <Operator1<SetPrototypePropertiesParameters>>::compiler_Equals_Operator_ptr_const_7bf7b, HashCode: <Operator1<SetPrototypePropertiesParameters>>::compiler_HashCode_const_b77d4, PrintToImpl: <Operator1<SetPrototypePropertiesParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_02510, PrintParameter: <Operator1<SetPrototypePropertiesParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_d457c, _of: std::marker::PhantomData } },
));

impl Operator1<SetPrototypePropertiesParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_6c470(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_SetPrototypePropertiesParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SetPrototypePropertiesParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_SetPrototypePropertiesParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_7bf7b(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<SetPrototypePropertiesParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_SetPrototypePropertiesParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_b77d4(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<SetPrototypePropertiesParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_SetPrototypePropertiesParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_d457c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_SetPrototypePropertiesParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_02510(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_d457c(this, os, verbose);
    }
}

pub static Operator1_SharedFunctionInfoRef_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<SharedFunctionInfoRef>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            SharedFunctionInfoRef,
            compiler_OpEqualTo_686cf<SharedFunctionInfoRef>,
            compiler_OpHash_b52b5<SharedFunctionInfoRef>,
        > {
            destroy: <Operator1<SharedFunctionInfoRef>>::compiler_dtor_70615,
            delete: |p0| unsafe {
                <Operator1<SharedFunctionInfoRef>>::compiler_dtor_70615(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<SharedFunctionInfoRef>>());
            },
            Equals: <Operator1<SharedFunctionInfoRef>>::compiler_Equals_Operator_ptr_const_34bcf,
            HashCode: <Operator1<SharedFunctionInfoRef>>::compiler_HashCode_const_06411,
            PrintToImpl:
                <Operator1<SharedFunctionInfoRef>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_c8b1f,
            PrintParameter:
                <Operator1<SharedFunctionInfoRef>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2a79c,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<SharedFunctionInfoRef> {
    #[inline]
    pub unsafe fn compiler_dtor_70615(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_SharedFunctionInfoRef(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SharedFunctionInfoRef,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_SharedFunctionInfoRef_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_34bcf(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<SharedFunctionInfoRef> { _empty: 0, _of: std::marker::PhantomData }
            .call_SharedFunctionInfoRef_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_06411(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<SharedFunctionInfoRef> { _empty: 0, _of: std::marker::PhantomData }
                .base_call_T_const_21f4f(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2a79c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::heap_refs::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                (*Self::parameter(this)).base.base,
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_c8b1f(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2a79c(this, os, verbose);
    }
}

pub static Operator1_ShiftKind_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>> {
        destroy: <Operator1<i32>>::compiler_dtor_ff704,
        delete: |p0| unsafe {
            <Operator1<i32>>::compiler_dtor_ff704(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<i32>>());
        },
        Equals: <Operator1<i32>>::compiler_Equals_Operator_ptr_const_70425,
        HashCode: <Operator1<i32>>::compiler_HashCode_const_f84bd,
        PrintToImpl: <Operator1<i32>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_f575c,
        PrintParameter: <Operator1<i32>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ddc4e,
        _of: std::marker::PhantomData,
    },
},));

pub static Operator1_S128ImmediateParameter_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<S128ImmediateParameter>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            S128ImmediateParameter,
            compiler_OpEqualTo_686cf<S128ImmediateParameter>,
            compiler_OpHash_b52b5<S128ImmediateParameter>,
        > {
            destroy: <Operator1<S128ImmediateParameter>>::compiler_dtor_dcf2b,
            delete: |p0| unsafe {
                <Operator1<S128ImmediateParameter>>::compiler_dtor_dcf2b(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<S128ImmediateParameter>>());
            },
            Equals: <Operator1<S128ImmediateParameter>>::compiler_Equals_Operator_ptr_const_bd9b3,
            HashCode: <Operator1<S128ImmediateParameter>>::compiler_HashCode_const_2db5e,
            PrintToImpl:
                <Operator1<S128ImmediateParameter>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_ff35b,
            PrintParameter:
                <Operator1<S128ImmediateParameter>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_fbf4f,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<S128ImmediateParameter> {
    #[inline]
    pub unsafe fn compiler_dtor_dcf2b(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_S128ImmediateParameter(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: S128ImmediateParameter,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_S128ImmediateParameter_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_bd9b3(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<S128ImmediateParameter> { _empty: 0, _of: std::marker::PhantomData }
            .call_S128ImmediateParameter_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_2db5e(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<S128ImmediateParameter> { _empty: 0, _of: std::marker::PhantomData }
                .call_S128ImmediateParameter_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_fbf4f(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_16(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_ff35b(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_fbf4f(this, os, verbose);
    }
}

pub static Operator1_SparseInputMask_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<SparseInputMask>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            SparseInputMask,
            compiler_OpEqualTo_686cf<SparseInputMask>,
            compiler_OpHash_b52b5<SparseInputMask>,
        > {
            destroy: <Operator1<SparseInputMask>>::compiler_dtor_d749f,
            delete: |p0| unsafe {
                <Operator1<SparseInputMask>>::compiler_dtor_d749f(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<SparseInputMask>>());
            },
            Equals: <Operator1<SparseInputMask>>::compiler_Equals_Operator_ptr_const_543d9,
            HashCode: <Operator1<SparseInputMask>>::compiler_HashCode_const_7661e,
            PrintToImpl: <Operator1<SparseInputMask>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25a4c,
            PrintParameter:
                <Operator1<SparseInputMask>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<SparseInputMask> {
    #[inline]
    pub unsafe fn compiler_dtor_d749f(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_SparseInputMask(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SparseInputMask,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_SparseInputMask_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_543d9(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<SparseInputMask> { _empty: 0, _of: std::marker::PhantomData }
            .call_SparseInputMask_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_7661e(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<SparseInputMask> { _empty: 0, _of: std::marker::PhantomData }
                .call_SparseInputMask_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_SparseInputMask_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25a4c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e(this, os, verbose);
    }
}

pub static Operator1_SpeculativeBigIntAsNParameters_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<SpeculativeBigIntAsNParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        SpeculativeBigIntAsNParameters,
        compiler_OpEqualTo_686cf<SpeculativeBigIntAsNParameters>,
        compiler_OpHash_b52b5<SpeculativeBigIntAsNParameters>,
    > {
        destroy: <Operator1<SpeculativeBigIntAsNParameters>>::compiler_dtor_bc257,
        delete: |p0| unsafe {
            <Operator1<SpeculativeBigIntAsNParameters>>::compiler_dtor_bc257(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<SpeculativeBigIntAsNParameters>>());
        },
        Equals: <Operator1<SpeculativeBigIntAsNParameters>>::compiler_Equals_Operator_ptr_const_99386,
        HashCode: <Operator1<SpeculativeBigIntAsNParameters>>::compiler_HashCode_const_42208,
        PrintToImpl:
            <Operator1<SpeculativeBigIntAsNParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_17f3b,
        PrintParameter:
            <Operator1<SpeculativeBigIntAsNParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_948dd,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<SpeculativeBigIntAsNParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_bc257(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_SpeculativeBigIntAsNParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SpeculativeBigIntAsNParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_SpeculativeBigIntAsNParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_99386(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<SpeculativeBigIntAsNParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_SpeculativeBigIntAsNParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_42208(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<SpeculativeBigIntAsNParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_SpeculativeBigIntAsNParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_948dd(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_SpeculativeBigIntAsNParameters_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_17f3b(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_948dd(this, os, verbose);
    }
}

pub static Operator1_StackCheckKind_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<u8, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>> {
            destroy: <Operator1<u8>>::compiler_dtor_60ed3,
            delete: |p0| unsafe {
                <Operator1<u8>>::compiler_dtor_60ed3(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<u8>>());
            },
            Equals: <Operator1<u8>>::compiler_Equals_Operator_ptr_const_8f6aa,
            HashCode: <Operator1<u8>>::compiler_HashCode_const_b583f,
            PrintToImpl: <Operator1<u8>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_cab96,
            PrintParameter: <Operator1<u8>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_d9782,
            _of: std::marker::PhantomData,
        },
    },));

pub static Operator1_StackSlotRepresentation_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<StackSlotRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        StackSlotRepresentation,
        compiler_OpEqualTo_686cf<StackSlotRepresentation>,
        compiler_OpHash_b52b5<StackSlotRepresentation>,
    > {
        destroy: <Operator1<StackSlotRepresentation>>::compiler_dtor_d881b,
        delete: |p0| unsafe {
            <Operator1<StackSlotRepresentation>>::compiler_dtor_d881b(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<StackSlotRepresentation>>());
        },
        Equals: <Operator1<StackSlotRepresentation>>::compiler_Equals_Operator_ptr_const_7810f,
        HashCode: <Operator1<StackSlotRepresentation>>::compiler_HashCode_const_dc5ce,
        PrintToImpl: <Operator1<StackSlotRepresentation>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_0d51a,
        PrintParameter:
            <Operator1<StackSlotRepresentation>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_07fa3,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<StackSlotRepresentation> {
    #[inline]
    pub unsafe fn compiler_dtor_d881b(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_StackSlotRepresentation(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: StackSlotRepresentation,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_StackSlotRepresentation_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_7810f(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<StackSlotRepresentation> { _empty: 0, _of: std::marker::PhantomData }
            .call_StackSlotRepresentation_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_dc5ce(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<StackSlotRepresentation> { _empty: 0, _of: std::marker::PhantomData }
                .call_StackSlotRepresentation_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_07fa3(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_StackSlotRepresentation(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_0d51a(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_07fa3(this, os, verbose);
    }
}

pub static Operator1_StoreGlobalParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<StoreGlobalParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            StoreGlobalParameters,
            compiler_OpEqualTo_686cf<StoreGlobalParameters>,
            compiler_OpHash_b52b5<StoreGlobalParameters>,
        > {
            destroy: <Operator1<StoreGlobalParameters>>::compiler_dtor_5ae9a,
            delete: |p0| unsafe {
                <Operator1<StoreGlobalParameters>>::compiler_dtor_5ae9a(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<StoreGlobalParameters>>());
            },
            Equals: <Operator1<StoreGlobalParameters>>::compiler_Equals_Operator_ptr_const_f1314,
            HashCode: <Operator1<StoreGlobalParameters>>::compiler_HashCode_const_dac72,
            PrintToImpl:
                <Operator1<StoreGlobalParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_2949c,
            PrintParameter:
                <Operator1<StoreGlobalParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ee48a,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<StoreGlobalParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_5ae9a(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_StoreGlobalParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: StoreGlobalParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_StoreGlobalParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_f1314(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<StoreGlobalParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_StoreGlobalParameters_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_dac72(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<StoreGlobalParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_StoreGlobalParameters_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ee48a(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_StoreGlobalParameters_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_2949c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ee48a(this, os, verbose);
    }
}

pub static Operator1_StoreLaneParameters_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<StoreLaneParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            StoreLaneParameters,
            compiler_OpEqualTo_686cf<StoreLaneParameters>,
            compiler_OpHash_b52b5<StoreLaneParameters>,
        > {
            destroy: <Operator1<StoreLaneParameters>>::compiler_dtor_ce2fa,
            delete: |p0| unsafe {
                <Operator1<StoreLaneParameters>>::compiler_dtor_ce2fa(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<StoreLaneParameters>>());
            },
            Equals: <Operator1<StoreLaneParameters>>::compiler_Equals_Operator_ptr_const_4e470,
            HashCode: <Operator1<StoreLaneParameters>>::compiler_HashCode_const_04987,
            PrintToImpl: <Operator1<StoreLaneParameters>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_27399,
            PrintParameter:
                <Operator1<StoreLaneParameters>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a454b,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<StoreLaneParameters> {
    #[inline]
    pub unsafe fn compiler_dtor_ce2fa(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_StoreLaneParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: StoreLaneParameters,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_StoreLaneParameters_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_4e470(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<StoreLaneParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_StoreLaneParameters_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_04987(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<StoreLaneParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_StoreLaneParameters_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a454b(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_StoreLaneParameters(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_27399(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_a454b(this, os, verbose);
    }
}

pub static Operator1_StorePairRepresentation_VTABLE: rt::Const<(
    rt::VTable<Operator1_vtable<StorePairRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<
        StorePairRepresentation,
        compiler_OpEqualTo_686cf<StorePairRepresentation>,
        compiler_OpHash_b52b5<StorePairRepresentation>,
    > {
        destroy: <Operator1<StorePairRepresentation>>::compiler_dtor_04fbb,
        delete: |p0| unsafe {
            <Operator1<StorePairRepresentation>>::compiler_dtor_04fbb(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<StorePairRepresentation>>());
        },
        Equals: <Operator1<StorePairRepresentation>>::compiler_Equals_Operator_ptr_const_200f0,
        HashCode: <Operator1<StorePairRepresentation>>::compiler_HashCode_const_2100d,
        PrintToImpl: <Operator1<StorePairRepresentation>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_297d4,
        PrintParameter:
            <Operator1<StorePairRepresentation>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_6b1f5,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<StorePairRepresentation> {
    #[inline]
    pub unsafe fn compiler_dtor_04fbb(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_StorePairRepresentation(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: StorePairRepresentation,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_StorePairRepresentation_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_200f0(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<StorePairRepresentation> { _empty: 0, _of: std::marker::PhantomData }
            .call_StorePairRepresentation_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_2100d(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<StorePairRepresentation> { _empty: 0, _of: std::marker::PhantomData }
                .call_StorePairRepresentation_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_6b1f5(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_StorePairRepresentation(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_297d4(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_6b1f5(this, os, verbose);
    }
}

pub static Operator1_StoreRepresentation_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<StoreRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            StoreRepresentation,
            compiler_OpEqualTo_686cf<StoreRepresentation>,
            compiler_OpHash_b52b5<StoreRepresentation>,
        > {
            destroy: <Operator1<StoreRepresentation>>::compiler_dtor_dfe43,
            delete: |p0| unsafe {
                <Operator1<StoreRepresentation>>::compiler_dtor_dfe43(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<StoreRepresentation>>());
            },
            Equals: <Operator1<StoreRepresentation>>::compiler_Equals_Operator_ptr_const_a53d4,
            HashCode: <Operator1<StoreRepresentation>>::compiler_HashCode_const_5f941,
            PrintToImpl: <Operator1<StoreRepresentation>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_a59b8,
            PrintParameter:
                <Operator1<StoreRepresentation>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_042c9,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<StoreRepresentation> {
    #[inline]
    pub unsafe fn compiler_dtor_dfe43(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_StoreRepresentation(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: StoreRepresentation,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_StoreRepresentation_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_a53d4(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<StoreRepresentation> { _empty: 0, _of: std::marker::PhantomData }
            .call_StoreRepresentation_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_5f941(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<StoreRepresentation> { _empty: 0, _of: std::marker::PhantomData }
                .call_StoreRepresentation_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_042c9(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_StoreRepresentation(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_a59b8(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_042c9(this, os, verbose);
    }
}

pub static Operator1_ToObjectMode_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<u8, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>> {
            destroy: <Operator1<u8>>::compiler_dtor_a54f9,
            delete: |p0| unsafe {
                <Operator1<u8>>::compiler_dtor_a54f9(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<u8>>());
            },
            Equals: <Operator1<u8>>::compiler_Equals_Operator_ptr_const_ed5d3,
            HashCode: <Operator1<u8>>::compiler_HashCode_const_7fc80,
            PrintToImpl: <Operator1<u8>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_82357,
            PrintParameter: <Operator1<u8>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_f3049,
            _of: std::marker::PhantomData,
        },
    },));

pub static Operator1_TrapId_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>> {
        destroy: <Operator1<i32>>::compiler_dtor_efe08,
        delete: |p0| unsafe {
            <Operator1<i32>>::compiler_dtor_efe08(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<i32>>());
        },
        Equals: <Operator1<i32>>::compiler_Equals_Operator_ptr_const_d9169,
        HashCode: <Operator1<i32>>::compiler_HashCode_const_89b45,
        PrintToImpl: <Operator1<i32>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813,
        PrintParameter: <Operator1<i32>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588,
        _of: std::marker::PhantomData,
    },
},));

pub static Operator1_TruncateKind_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>> {
            destroy: <Operator1<i32>>::compiler_dtor_c548b,
            delete: |p0| unsafe {
                <Operator1<i32>>::compiler_dtor_c548b(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<i32>>());
            },
            Equals: <Operator1<i32>>::compiler_Equals_Operator_ptr_const_4e4e2,
            HashCode: <Operator1<i32>>::compiler_HashCode_const_ffbd2,
            PrintToImpl: <Operator1<i32>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_a62ff,
            PrintParameter: <Operator1<i32>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ac5a2,
            _of: std::marker::PhantomData,
        },
    },));

pub static Operator1_Type_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<Type>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1_vtable::<Type, compiler_OpEqualTo_686cf<Type>, compiler_OpHash_b52b5<Type>> {
        destroy: <Operator1<Type>>::compiler_dtor_d5963,
        delete: |p0| unsafe {
            <Operator1<Type>>::compiler_dtor_d5963(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<Type>>());
        },
        Equals: <Operator1<Type>>::compiler_Equals_Operator_ptr_const_83092,
        HashCode: <Operator1<Type>>::compiler_HashCode_const_2120d,
        PrintToImpl: <Operator1<Type>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_9cccb,
        PrintParameter: <Operator1<Type>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2556c,
        _of: std::marker::PhantomData,
    },
},));

impl Operator1<Type> {
    #[inline]
    pub unsafe fn compiler_dtor_d5963(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_Type(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: Type,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_Type_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_83092(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<Type> { _empty: 0, _of: std::marker::PhantomData }
            .call_Type_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_2120d(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<Type> { _empty: 0, _of: std::marker::PhantomData }.call_Type_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2556c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::turbofan_types::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_9cccb(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2556c(this, os, verbose);
    }
}

pub static Operator1_TypedObjectStateInfo_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<TypedObjectStateInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            TypedObjectStateInfo,
            compiler_OpEqualTo_686cf<TypedObjectStateInfo>,
            compiler_OpHash_b52b5<TypedObjectStateInfo>,
        > {
            destroy: <Operator1<TypedObjectStateInfo>>::compiler_dtor_0964f,
            delete: |p0| unsafe {
                <Operator1<TypedObjectStateInfo>>::compiler_dtor_0964f(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<TypedObjectStateInfo>>());
            },
            Equals: <Operator1<TypedObjectStateInfo>>::compiler_Equals_Operator_ptr_const_5ad6e,
            HashCode: <Operator1<TypedObjectStateInfo>>::compiler_HashCode_const_b5344,
            PrintToImpl: <Operator1<TypedObjectStateInfo>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_a3b44,
            PrintParameter:
                <Operator1<TypedObjectStateInfo>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_908fd,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<TypedObjectStateInfo> {
    #[inline]
    pub unsafe fn compiler_dtor_0964f(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_TypedObjectStateInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TypedObjectStateInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_TypedObjectStateInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_5ad6e(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<TypedObjectStateInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call_TypedObjectStateInfo_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_b5344(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<TypedObjectStateInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TypedObjectStateInfo_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_908fd(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_TypedObjectStateInfo_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_a3b44(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_908fd(this, os, verbose);
    }
}

pub static Operator1_TypedStateValueInfo_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<TypedStateValueInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            TypedStateValueInfo,
            compiler_OpEqualTo_686cf<TypedStateValueInfo>,
            compiler_OpHash_b52b5<TypedStateValueInfo>,
        > {
            destroy: <Operator1<TypedStateValueInfo>>::compiler_dtor_97184,
            delete: |p0| unsafe {
                <Operator1<TypedStateValueInfo>>::compiler_dtor_97184(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<TypedStateValueInfo>>());
            },
            Equals: <Operator1<TypedStateValueInfo>>::compiler_Equals_Operator_ptr_const_83e3e,
            HashCode: <Operator1<TypedStateValueInfo>>::compiler_HashCode_const_a4425,
            PrintToImpl: <Operator1<TypedStateValueInfo>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_dcb8c,
            PrintParameter:
                <Operator1<TypedStateValueInfo>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_7dd2d,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<TypedStateValueInfo> {
    #[inline]
    pub unsafe fn compiler_dtor_97184(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_TypedStateValueInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TypedStateValueInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_TypedStateValueInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_83e3e(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<TypedStateValueInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call_TypedStateValueInfo_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_a4425(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<TypedStateValueInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_TypedStateValueInfo_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_7dd2d(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_TypedStateValueInfo_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_dcb8c(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_7dd2d(this, os, verbose);
    }
}

pub static Operator1_UseInfo_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<UseInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<UseInfo, compiler_OpEqualTo_686cf<UseInfo>, compiler_OpHash_b52b5<UseInfo>> {
            destroy: <Operator1<UseInfo>>::compiler_dtor_25f81,
            delete: |p0| unsafe {
                <Operator1<UseInfo>>::compiler_dtor_25f81(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<UseInfo>>());
            },
            Equals: <Operator1<UseInfo>>::compiler_Equals_Operator_ptr_const_d82f3,
            HashCode: <Operator1<UseInfo>>::compiler_HashCode_const_91953,
            PrintToImpl: <Operator1<UseInfo>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5023b,
            PrintParameter: <Operator1<UseInfo>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_76847,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<UseInfo> {
    #[inline]
    pub unsafe fn compiler_dtor_25f81(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_UseInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: UseInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_UseInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_d82f3(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<UseInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call_UseInfo_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_91953(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<UseInfo> { _empty: 0, _of: std::marker::PhantomData }.call_UseInfo_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_76847(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::use_info::op_shl(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                Self::parameter(this),
            ),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5023b(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_76847(this, os, verbose);
    }
}

pub static Operator1_WasmElementInfo_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<WasmElementInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            WasmElementInfo,
            compiler_OpEqualTo_686cf<WasmElementInfo>,
            compiler_OpHash_b52b5<WasmElementInfo>,
        > {
            destroy: <Operator1<WasmElementInfo>>::compiler_dtor_b6a1b,
            delete: |p0| unsafe {
                <Operator1<WasmElementInfo>>::compiler_dtor_b6a1b(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<WasmElementInfo>>());
            },
            Equals: <Operator1<WasmElementInfo>>::compiler_Equals_Operator_ptr_const_4f0ee,
            HashCode: <Operator1<WasmElementInfo>>::compiler_HashCode_const_47292,
            PrintToImpl: <Operator1<WasmElementInfo>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_4d891,
            PrintParameter:
                <Operator1<WasmElementInfo>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_3d69a,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<WasmElementInfo> {
    #[inline]
    pub unsafe fn compiler_dtor_b6a1b(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_WasmElementInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: WasmElementInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_WasmElementInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_4f0ee(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<WasmElementInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call_WasmElementInfo_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_47292(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<WasmElementInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_WasmElementInfo_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_3d69a(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_WasmElementInfo_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_4d891(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_3d69a(this, os, verbose);
    }
}

pub static Operator1_WasmFieldInfo_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<WasmFieldInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            WasmFieldInfo,
            compiler_OpEqualTo_686cf<WasmFieldInfo>,
            compiler_OpHash_b52b5<WasmFieldInfo>,
        > {
            destroy: <Operator1<WasmFieldInfo>>::compiler_dtor_6cd58,
            delete: |p0| unsafe {
                <Operator1<WasmFieldInfo>>::compiler_dtor_6cd58(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<WasmFieldInfo>>());
            },
            Equals: <Operator1<WasmFieldInfo>>::compiler_Equals_Operator_ptr_const_d4f10,
            HashCode: <Operator1<WasmFieldInfo>>::compiler_HashCode_const_39af4,
            PrintToImpl: <Operator1<WasmFieldInfo>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_79e9f,
            PrintParameter: <Operator1<WasmFieldInfo>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_3b44d,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<WasmFieldInfo> {
    #[inline]
    pub unsafe fn compiler_dtor_6cd58(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_WasmFieldInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: WasmFieldInfo,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_WasmFieldInfo_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_d4f10(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<WasmFieldInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call_WasmFieldInfo_ref(Self::parameter(this), Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_39af4(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<WasmFieldInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_WasmFieldInfo_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_3b44d(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_WasmFieldInfo_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_79e9f(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_3b44d(this, os, verbose);
    }
}

pub static Operator1_WasmTypeCheckConfig_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<WasmTypeCheckConfig>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<
            WasmTypeCheckConfig,
            compiler_OpEqualTo_686cf<WasmTypeCheckConfig>,
            compiler_OpHash_b52b5<WasmTypeCheckConfig>,
        > {
            destroy: <Operator1<WasmTypeCheckConfig>>::compiler_dtor_63608,
            delete: |p0| unsafe {
                <Operator1<WasmTypeCheckConfig>>::compiler_dtor_63608(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<WasmTypeCheckConfig>>());
            },
            Equals: <Operator1<WasmTypeCheckConfig>>::compiler_Equals_Operator_ptr_const_3e949,
            HashCode: <Operator1<WasmTypeCheckConfig>>::compiler_HashCode_const_a0a0c,
            PrintToImpl: <Operator1<WasmTypeCheckConfig>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_1e40d,
            PrintParameter:
                <Operator1<WasmTypeCheckConfig>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_5869a,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<WasmTypeCheckConfig> {
    #[inline]
    pub unsafe fn compiler_dtor_63608(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_WasmTypeCheckConfig(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: WasmTypeCheckConfig,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_WasmTypeCheckConfig_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_3e949(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<WasmTypeCheckConfig> { _empty: 0, _of: std::marker::PhantomData }
            .call_WasmTypeCheckConfig_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_a0a0c(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<WasmTypeCheckConfig> { _empty: 0, _of: std::marker::PhantomData }
                .call_WasmTypeCheckConfig_ref(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_5869a(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_WasmTypeCheckConfig_ref(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_1e40d(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_5869a(this, os, verbose);
    }
}

pub static Operator1_ValueType_VTABLE: rt::Const<(rt::VTable<Operator1_vtable<ValueType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1_vtable::<ValueType, compiler_OpEqualTo_686cf<ValueType>, compiler_OpHash_b52b5<ValueType>> {
            destroy: <Operator1<ValueType>>::compiler_dtor_7be6c,
            delete: |p0| unsafe {
                <Operator1<ValueType>>::compiler_dtor_7be6c(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Operator1<ValueType>>());
            },
            Equals: <Operator1<ValueType>>::compiler_Equals_Operator_ptr_const_f8990,
            HashCode: <Operator1<ValueType>>::compiler_HashCode_const_f174c,
            PrintToImpl: <Operator1<ValueType>>::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_17e4f,
            PrintParameter: <Operator1<ValueType>>::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_c4b17,
            _of: std::marker::PhantomData,
        },
    },));

impl Operator1<ValueType> {
    #[inline]
    pub unsafe fn compiler_dtor_7be6c(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor_ValueType(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ValueType,
    ) {
        Operator::ctor(
            this as *mut Operator,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        (*this).base.vptr = &raw const Operator1_ValueType_VTABLE.0.0.slots as *const rt::Table;
        (*this).parameter_ = parameter;
    }

    #[inline]
    pub unsafe fn compiler_Equals_Operator_ptr_const_f8990(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        __Cr_equal_to_7c429::<ValueType> { _empty: 0, _of: std::marker::PhantomData }
            .call_ValueType_ref(*Self::parameter(this), *Self::parameter(Self::Cast(other)))
    }

    #[inline]
    pub unsafe fn compiler_HashCode_const_f174c(this: *const Self) -> usize {
        hash_combine_u16_usize(
            Operator::opcode(this as *const Operator),
            hash::<ValueType> { _empty: 0, _of: std::marker::PhantomData }.call_ValueType_ref(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn compiler_PrintParameter_ostream_ref_PrintVerbosity_const_c4b17(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_ValueType(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), *Self::parameter(this)),
            c"]".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_17e4f(
        this: *const Self,
        os: *mut ostream,
        verbose: Operator_PrintVerbosity,
    ) {
        op_shl_char_traits_i8_i8_ptr(os, Operator::mnemonic(this as *const Operator));
        Self::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_c4b17(this, os, verbose);
    }
}

impl<T: Copy, Pred: Copy, Hash: Copy> Operator1<T, Pred, Hash> {
    #[inline]
    pub unsafe fn Cast(op: *const Operator) -> *const Self { op as *const Self }

    #[inline]
    pub unsafe fn parameter(this: *const Self) -> *const T { &raw const (*this).parameter_ }
}

/// Helper to extract parameters from Operator1<*> operator.
#[inline]
pub unsafe fn OpParameter<T: Copy, U: Copy, V: Copy>(op: *const Operator) -> *const T {
    Operator1::<T, U, V>::parameter(Operator1::<T, U, V>::Cast(op))
}

/// NOTE: We have to be careful to use the right equal/hash functions below, for
/// float/double we always use the ones operating on the bit level, for Handle<>
/// we always use the ones operating on the location level.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpEqualTo_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpHash_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct compiler_OpEqualTo_47585<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct compiler_OpHash_e91c9<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}
