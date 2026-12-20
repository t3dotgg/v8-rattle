// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/operator.cc, src/compiler/operator.h

use crate::lib::functional::equal_to;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::CharTraitsI8;
use crate::src::base::flags::Flags;
use crate::src::base::hashing::{BitEqualToF32, BitEqualToF64, BitHashF32, BitHashF64, hash, hash_combine};
use crate::src::base::logging::{cmp_le_impl_usize, v8_fatal};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::{
    BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType, MAX_INT, SilenceNanMode,
};
use crate::src::compiler::common_operator::{
    AssertParameters, BranchParameters, DeoptimizeParameters, ExitMachineGraphParameters, IfValueParameters,
    LoadTrustedPointerParameters, ObjectStateInfo, ParameterInfo, RegionObservability, RelocatablePtrConstantInfo,
    SLVerifierHintParameters, SelectParameters, SparseInputMask, TrapId, TypedObjectStateInfo, TypedStateValueInfo,
};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::globals::{CheckForMinusZeroMode, StackCheckKind};
use crate::src::compiler::heap_refs::{MapRef, ScopeInfoRef, SharedFunctionInfoRef, print_object_ref};
use crate::src::compiler::js_operator::{
    CallForwardVarargsParameters, CallParameters, CallRuntimeParameters, CloneObjectParameters,
    ConstructForwardVarargsParameters, ConstructParameters, ContextAccess, CreateArrayIteratorParameters,
    CreateArrayParameters, CreateBoundFunctionParameters, CreateCollectionIteratorParameters,
    CreateFunctionContextParameters, CreateGeneratorObjectParameters, CreateLiteralParameters,
    DefineNamedOwnPropertyParameters, EmbeddedHintParameter, FeedbackParameter, ForInParameters, ForOfNextParameters,
    GetIteratorParameters, GetTemplateObjectParameters, JSWasmCallParameters, LoadGlobalParameters, NamedAccess,
    PropertyAccess, SetPrototypePropertiesParameters, StoreGlobalParameters, ToObjectMode,
};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{
    AtomicLoadParameters, AtomicOpParameters, AtomicStoreParameters, LoadLaneParameters, LoadTransformParameters,
    S128ImmediateParameter, ShiftKind, StackSlotRepresentation, StoreLaneParameters, StorePairRepresentation,
    StoreRepresentation, TruncateKind, print_s128_immediate_parameter,
};
use crate::src::compiler::operator::{
    OpEqualTo, OpEqualToF32, OpEqualToF64, OpHash, OpHashF32, OpHashF64, Operator, Operator1, Operator1FeedbackCell,
    Operator1HeapObject, Operator1Vtable, Operator1VtableFeedbackCell, Operator1VtableHeapObject, OperatorProperty,
    PrintVerbosity,
};
use crate::src::compiler::simplified_operator::{
    AllocateParameters, AssertNotNullParameters, BigIntOperationHint, BigIntOperationParameters, CheckBoundsParameters,
    CheckFloat64HoleParameters, CheckHomomorphicParameters, CheckIfParameters, CheckMapsParameters,
    CheckMinusZeroParameters, CheckParameters, CheckTaggedInputParameters, ElementAccess, ElementsTransition,
    ElementsTransitionWithMultipleSources, FastApiCallParameters, FieldAccess, GrowFastElementsParameters,
    LoadDictionaryFieldParameters, NewArgumentsElementsParameters, NumberOperationHint, NumberOperationParameters,
    ObjectAccess, SpeculativeBigIntAsNParameters, TransitionAndStoreElementParameters,
    TransitionAndStoreNonNumberElementParameters, TransitionAndStoreNumberElementParameters, WasmElementInfo,
    WasmFieldInfo,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::wasm_compiler_definitions::WasmTypeCheckConfig;
use crate::src::handles::handles::{Handle, HandleEqualTo, HandleHash};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::Float64;
use crate::src::wasm::struct_types::ArrayType;
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone::ZoneObject;
use crate::src::zone::zone_compact_set::ZoneCompactSet;

impl Operator1<bool> {
    #[inline]
    pub unsafe fn destroy_bool(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_bool(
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
        parameter: bool,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_BOOL_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_bool(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<bool> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_bool(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<bool> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<*const i8> {
    #[inline]
    pub unsafe fn destroy_str(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_str(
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
        parameter: *const i8,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_STR_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_str(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<*const i8> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_str(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<*const i8> { _empty: 0, _of: std::marker::PhantomData }.call_3::<i8>(*Self::parameter(this)),
        )
    }
}

impl Operator1<*const CallDescriptor> {
    #[inline]
    pub unsafe fn destroy_call_descriptor(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_call_descriptor(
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
        parameter: *const CallDescriptor,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CALL_DESCRIPTOR_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_call_descriptor(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<*const CallDescriptor> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_call_descriptor(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<*const CallDescriptor> { _empty: 0, _of: std::marker::PhantomData }
                .call_3::<CallDescriptor>(*Self::parameter(this)),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_print_parameter(this: *const Self, os: *mut ostream, verbose: PrintVerbosity) {
        ((**(this as *const *const Operator1Vtable<*const CallDescriptor>)).print_parameter)(this, os, verbose as i32)
    }

    #[inline]
    pub unsafe fn print_to_impl_call_descriptor(this: *const Self, os: *mut ostream, verbose: PrintVerbosity) {
        print_str(os, Operator::mnemonic(this as *const Operator));
        Self::dyn_print_parameter(this, os, verbose);
    }
}

impl Operator1<*const ArrayType> {
    #[inline]
    pub unsafe fn destroy_array_type(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_array_type(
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
        parameter: *const ArrayType,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_ARRAY_TYPE_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_array_type(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<*const ArrayType> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_array_type(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<*const ArrayType> { _empty: 0, _of: std::marker::PhantomData }
                .call_3::<ArrayType>(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn print_to_impl_array_type(this: *const Self, os: *mut ostream, verbose: PrintVerbosity) {
        print_str(os, Operator::mnemonic(this as *const Operator));
        Self::print_parameter_ostream_4(this, os, verbose);
    }
}

impl Operator1<f64, OpEqualToF64, OpHashF64> {
    #[inline]
    pub unsafe fn destroy_f64(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_f64(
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
        parameter: f64,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_F64_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_f64(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        BitEqualToF64 { _empty: 0 }.call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_f64(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            BitHashF64 { _empty: 0 }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<f32, OpEqualToF32, OpHashF32> {
    #[inline]
    pub unsafe fn destroy_f32(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_f32(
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
        parameter: f32,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_F32_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_f32(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        BitEqualToF32 { _empty: 0 }.call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_f32(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            BitHashF32 { _empty: 0 }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<i32> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn destroy_trap_id(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_i32(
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
        parameter: i32,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_I32_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn construct_trap_id(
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
        parameter: TrapId,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_TRAP_ID_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_i32(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<i32> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn equals_trap_id(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<i32> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_i32(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_i32(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn hash_code_trap_id(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<i32> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<isize> {
    #[inline]
    pub unsafe fn destroy_isize(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_isize(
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
        parameter: isize,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_ISIZE_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_isize(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<isize> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_isize(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<isize> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<u32> {
    #[inline]
    pub unsafe fn destroy_u32(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn destroy_external_array_type(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_u32(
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
        parameter: u32,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_U32_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn construct_external_array_type(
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
        parameter: ExternalArrayType,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_EXTERNAL_ARRAY_TYPE_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_u32(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<u32> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn equals_external_array_type(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<u32> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_u32(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<u32> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn hash_code_external_array_type(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<u32> { _empty: 0, _of: std::marker::PhantomData }.call_external_array_type(*Self::parameter(this)),
        )
    }

    // For most parameter types, we have only a verbose way to print them, namely
    // ostream << parameter. But for some types it is particularly useful to have
    // a shorter way to print them for the node labels in Turbolizer. The
    // following method can be overridden to provide a concise and a verbose
    // printing of a parameter.

    #[inline]
    pub unsafe fn print_parameter_external_array_type(this: *const Self, os: *mut ostream, verbose: PrintVerbosity) {
        print_str(ostream::shl_i32(print_str(os, c"[".as_ptr()), *Self::parameter(this) as i32), c"]".as_ptr());
    }

    #[inline]
    pub unsafe fn print_to_impl_external_array_type(this: *const Self, os: *mut ostream, verbose: PrintVerbosity) {
        print_str(os, Operator::mnemonic(this as *const Operator));
        Self::print_parameter_external_array_type(this, os, verbose);
    }
}

impl Operator1<usize> {
    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_usize(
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
        parameter: usize,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_USIZE_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_usize(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<usize> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_usize(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<usize> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<AtomicMemoryOrder> {
    #[inline]
    pub unsafe fn destroy_atomic_memory_order(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_atomic_memory_order(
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
        parameter: AtomicMemoryOrder,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_ATOMIC_MEMORY_ORDER_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_atomic_memory_order(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<u8> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_atomic_memory_order(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<BranchHint> {
    #[inline]
    pub unsafe fn destroy_branch_hint(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_branch_hint(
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
        parameter: BranchHint,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_BRANCH_HINT_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_branch_hint(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<BranchHint> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_branch_hint(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<BranchHint> { _empty: 0, _of: std::marker::PhantomData }
                .call_3::<BranchHint>(*Self::parameter(this)),
        )
    }
}

impl Operator1<ConvertReceiverMode> {
    #[inline]
    pub unsafe fn destroy_convert_receiver_mode(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_convert_receiver_mode(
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
        parameter: ConvertReceiverMode,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CONVERT_RECEIVER_MODE_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_convert_receiver_mode(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ConvertReceiverMode> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_convert_receiver_mode(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ConvertReceiverMode> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<CreateArgumentsType> {
    #[inline]
    pub unsafe fn destroy_create_arguments_type(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_create_arguments_type(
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
        parameter: CreateArgumentsType,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CREATE_ARGUMENTS_TYPE_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_create_arguments_type(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CreateArgumentsType> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_create_arguments_type(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CreateArgumentsType> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<ElementsKind> {
    #[inline]
    pub unsafe fn destroy_elements_kind(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_elements_kind(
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
        parameter: ElementsKind,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_ELEMENTS_KIND_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_elements_kind(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ElementsKind> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_elements_kind(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ElementsKind> { _empty: 0, _of: std::marker::PhantomData }
                .call_3::<ElementsKind>(*Self::parameter(this)),
        )
    }
}

impl Operator1<ExternalReference> {
    #[inline]
    pub unsafe fn destroy_external_reference(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_external_reference(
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
        parameter: ExternalReference,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_EXTERNAL_REFERENCE_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_external_reference(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ExternalReference> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_external_reference(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ExternalReference> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<Float64> {
    #[inline]
    pub unsafe fn destroy_float64(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_float64(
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
        parameter: Float64,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_FLOAT64_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_float64(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<Float64> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_float64(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<Float64> { _empty: 0, _of: std::marker::PhantomData }.call_3::<Float64>(*Self::parameter(this)),
        )
    }
}

impl Operator1FeedbackCell {
    #[inline]
    pub unsafe fn destroy_feedback_cell(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_feedback_cell(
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
        parameter: Handle<FeedbackCell>,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_FEEDBACK_CELL_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_feedback_cell(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        HandleEqualTo::<FeedbackCell> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_feedback_cell(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            HandleHash::<FeedbackCell> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1HeapObject {
    #[inline]
    pub unsafe fn destroy_heap_object(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_heap_object(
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
        parameter: Handle<HeapObject>,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_HEAP_OBJECT_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_heap_object(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        HandleEqualTo::<HeapObject> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_heap_object(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            HandleHash::<HeapObject> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<MachineRepresentation> {
    #[inline]
    pub unsafe fn destroy_machine_representation(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_machine_representation(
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
        parameter: MachineRepresentation,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_MACHINE_REPRESENTATION_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_machine_representation(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<MachineRepresentation> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_machine_representation(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<MachineRepresentation> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<MachineType> {
    #[inline]
    pub unsafe fn destroy_machine_type(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_machine_type(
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
        parameter: MachineType,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_MACHINE_TYPE_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_machine_type(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<MachineType> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_machine_type(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<MachineType> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<SilenceNanMode> {
    #[inline]
    pub unsafe fn destroy_silence_nan_mode(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_silence_nan_mode(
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
        parameter: SilenceNanMode,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_SILENCE_NAN_MODE_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_silence_nan_mode(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<SilenceNanMode> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_silence_nan_mode(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<SilenceNanMode> { _empty: 0, _of: std::marker::PhantomData }
                .call_3::<SilenceNanMode>(*Self::parameter(this)),
        )
    }
}

impl Operator1<ZoneCompactSet<MapRef>> {
    #[inline]
    pub unsafe fn destroy_map_ref(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_map_ref(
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
        parameter: ZoneCompactSet<MapRef>,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_MAP_REF_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_map_ref(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ZoneCompactSet<MapRef>> { _empty: 0, _of: std::marker::PhantomData }
            .call_4::<ZoneCompactSet<MapRef>, MapRef>(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_map_ref(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ZoneCompactSet<MapRef>> { _empty: 0, _of: std::marker::PhantomData }
                .call_3::<MapRef>(*Self::parameter(this)),
        )
    }
}

impl Operator1<TransitionAndStoreElementParameters> {
    #[inline]
    pub unsafe fn destroy_transition_and_store_element_parameters(this: *mut Self) {
        Operator::destroy(this as *mut Operator);
    }

    #[inline]
    pub unsafe fn construct_transition_and_store_element_parameters(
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
        parameter: TransitionAndStoreElementParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_TRANSITION_AND_STORE_ELEMENT_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_transition_and_store_element_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<TransitionAndStoreElementParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_transition_and_store_element_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<TransitionAndStoreElementParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1<TransitionAndStoreNonNumberElementParameters> {
    #[inline]
    pub unsafe fn destroy_transition_and_store_non_number_element_parameters(this: *mut Self) {
        Operator::destroy(this as *mut Operator);
    }

    #[inline]
    pub unsafe fn construct_transition_and_store_non_number_element_parameters(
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
        parameter: TransitionAndStoreNonNumberElementParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_TRANSITION_AND_STORE_NON_NUMBER_ELEMENT_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_transition_and_store_non_number_element_parameters(
        this: *const Self,
        other: *const Operator,
    ) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<TransitionAndStoreNonNumberElementParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_transition_and_store_non_number_element_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<TransitionAndStoreNonNumberElementParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1<TransitionAndStoreNumberElementParameters> {
    #[inline]
    pub unsafe fn destroy_transition_and_store_number_element_parameters(this: *mut Self) {
        Operator::destroy(this as *mut Operator);
    }

    #[inline]
    pub unsafe fn construct_transition_and_store_number_element_parameters(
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
        parameter: TransitionAndStoreNumberElementParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_TRANSITION_AND_STORE_NUMBER_ELEMENT_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_transition_and_store_number_element_parameters(
        this: *const Self,
        other: *const Operator,
    ) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<TransitionAndStoreNumberElementParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_transition_and_store_number_element_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<TransitionAndStoreNumberElementParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1<AllocateParameters> {
    #[inline]
    pub unsafe fn destroy_allocate_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_allocate_parameters(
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
        parameter: AllocateParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_ALLOCATE_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_allocate_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<AllocateParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_allocate_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<AllocateParameters> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<AssertNotNullParameters> {
    #[inline]
    pub unsafe fn destroy_assert_not_null_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_assert_not_null_parameters(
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
        parameter: AssertNotNullParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_ASSERT_NOT_NULL_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_assert_not_null_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<AssertNotNullParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_assert_not_null_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<AssertNotNullParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<AssertParameters> {
    #[inline]
    pub unsafe fn destroy_assert_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_assert_parameters(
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
        parameter: AssertParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_ASSERT_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_assert_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<AssertParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_assert_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<AssertParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<AtomicLoadParameters> {
    #[inline]
    pub unsafe fn destroy_atomic_load_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_atomic_load_parameters(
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
        parameter: AtomicLoadParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_ATOMIC_LOAD_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_atomic_load_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<AtomicLoadParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_atomic_load_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<AtomicLoadParameters> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<AtomicOpParameters> {
    #[inline]
    pub unsafe fn destroy_atomic_op_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_atomic_op_parameters(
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
        parameter: AtomicOpParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_ATOMIC_OP_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_atomic_op_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<AtomicOpParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_atomic_op_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<AtomicOpParameters> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<AtomicStoreParameters> {
    #[inline]
    pub unsafe fn destroy_atomic_store_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_atomic_store_parameters(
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
        parameter: AtomicStoreParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_ATOMIC_STORE_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_atomic_store_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<AtomicStoreParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_atomic_store_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<AtomicStoreParameters> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<BigIntOperationHint> {
    #[inline]
    pub unsafe fn destroy_bigint_operation_hint(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_bigint_operation_hint(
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
        parameter: BigIntOperationHint,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_BIGINT_OPERATION_HINT_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_bigint_operation_hint(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<BigIntOperationHint> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_bigint_operation_hint(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<BigIntOperationHint> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<BigIntOperationParameters> {
    #[inline]
    pub unsafe fn destroy_bigint_operation_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_bigint_operation_parameters(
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
        parameter: BigIntOperationParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_BIGINT_OPERATION_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_bigint_operation_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<BigIntOperationParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_bigint_operation_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<BigIntOperationParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<BranchParameters> {
    #[inline]
    pub unsafe fn destroy_branch_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_branch_parameters(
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
        parameter: BranchParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_BRANCH_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_branch_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<BranchParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_branch_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<BranchParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CallForwardVarargsParameters> {
    #[inline]
    pub unsafe fn destroy_call_forward_varargs_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_call_forward_varargs_parameters(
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
        parameter: CallForwardVarargsParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CALL_FORWARD_VARARGS_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_call_forward_varargs_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CallForwardVarargsParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_call_forward_varargs_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CallForwardVarargsParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1<CallParameters> {
    #[inline]
    pub unsafe fn destroy_call_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_call_parameters(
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
        parameter: CallParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CALL_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_call_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CallParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call_2(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_call_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CallParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CallRuntimeParameters> {
    #[inline]
    pub unsafe fn destroy_call_runtime_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_call_runtime_parameters(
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
        parameter: CallRuntimeParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CALL_RUNTIME_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_call_runtime_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CallRuntimeParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_call_runtime_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CallRuntimeParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CheckBoundsParameters> {
    #[inline]
    pub unsafe fn destroy_check_bounds_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_check_bounds_parameters(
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
        parameter: CheckBoundsParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CHECK_BOUNDS_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_check_bounds_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CheckBoundsParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_check_bounds_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CheckBoundsParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CheckFloat64HoleParameters> {
    #[inline]
    pub unsafe fn destroy_check_float64_hole_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_check_float64_hole_parameters(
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
        parameter: CheckFloat64HoleParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CHECK_FLOAT64_HOLE_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_check_float64_hole_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CheckFloat64HoleParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_check_float64_hole_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CheckFloat64HoleParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CheckForMinusZeroMode> {
    #[inline]
    pub unsafe fn destroy_check_for_minus_zero_mode(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_check_for_minus_zero_mode(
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
        parameter: CheckForMinusZeroMode,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CHECK_FOR_MINUS_ZERO_MODE_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_check_for_minus_zero_mode(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CheckForMinusZeroMode> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_check_for_minus_zero_mode(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CheckForMinusZeroMode> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<CheckHomomorphicParameters> {
    #[inline]
    pub unsafe fn destroy_check_homomorphic_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_check_homomorphic_parameters(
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
        parameter: CheckHomomorphicParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CHECK_HOMOMORPHIC_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_check_homomorphic_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CheckHomomorphicParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_check_homomorphic_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CheckHomomorphicParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CheckIfParameters> {
    #[inline]
    pub unsafe fn destroy_check_if_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_check_if_parameters(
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
        parameter: CheckIfParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CHECK_IF_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_check_if_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CheckIfParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_check_if_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CheckIfParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CheckMapsParameters> {
    #[inline]
    pub unsafe fn destroy_check_maps_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_check_maps_parameters(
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
        parameter: CheckMapsParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CHECK_MAPS_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_check_maps_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CheckMapsParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_check_maps_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CheckMapsParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CheckMinusZeroParameters> {
    #[inline]
    pub unsafe fn destroy_check_minus_zero_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_check_minus_zero_parameters(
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
        parameter: CheckMinusZeroParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CHECK_MINUS_ZERO_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_check_minus_zero_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CheckMinusZeroParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_check_minus_zero_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CheckMinusZeroParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CheckParameters> {
    #[inline]
    pub unsafe fn destroy_check_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_check_parameters(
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
        parameter: CheckParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CHECK_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_check_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CheckParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_check_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CheckParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CheckTaggedInputParameters> {
    #[inline]
    pub unsafe fn destroy_check_tagged_input_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_check_tagged_input_parameters(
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
        parameter: CheckTaggedInputParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CHECK_TAGGED_INPUT_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_check_tagged_input_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CheckTaggedInputParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_check_tagged_input_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CheckTaggedInputParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CloneObjectParameters> {
    #[inline]
    pub unsafe fn destroy_clone_object_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_clone_object_parameters(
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
        parameter: CloneObjectParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CLONE_OBJECT_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_clone_object_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CloneObjectParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_clone_object_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CloneObjectParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<ConstructForwardVarargsParameters> {
    #[inline]
    pub unsafe fn destroy_construct_forward_varargs_parameters(this: *mut Self) {
        Operator::destroy(this as *mut Operator);
    }

    #[inline]
    pub unsafe fn construct_construct_forward_varargs_parameters(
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
        parameter: ConstructForwardVarargsParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CONSTRUCT_FORWARD_VARARGS_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_construct_forward_varargs_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ConstructForwardVarargsParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_construct_forward_varargs_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ConstructForwardVarargsParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call(*Self::parameter(this)),
        )
    }
}

impl Operator1<ConstructParameters> {
    #[inline]
    pub unsafe fn destroy_construct_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_construct_parameters(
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
        parameter: ConstructParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CONSTRUCT_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_construct_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ConstructParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_construct_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ConstructParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<ContextAccess> {
    #[inline]
    pub unsafe fn destroy_context_access(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_context_access(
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
        parameter: ContextAccess,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CONTEXT_ACCESS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_context_access(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ContextAccess> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_context_access(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ContextAccess> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CreateArrayIteratorParameters> {
    #[inline]
    pub unsafe fn destroy_create_array_iterator_parameters(this: *mut Self) {
        Operator::destroy(this as *mut Operator);
    }

    #[inline]
    pub unsafe fn construct_create_array_iterator_parameters(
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
        parameter: CreateArrayIteratorParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CREATE_ARRAY_ITERATOR_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_create_array_iterator_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CreateArrayIteratorParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_create_array_iterator_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CreateArrayIteratorParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CreateArrayParameters> {
    #[inline]
    pub unsafe fn destroy_create_array_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_create_array_parameters(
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
        parameter: CreateArrayParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CREATE_ARRAY_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_create_array_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CreateArrayParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_create_array_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CreateArrayParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CreateBoundFunctionParameters> {
    #[inline]
    pub unsafe fn destroy_create_bound_function_parameters(this: *mut Self) {
        Operator::destroy(this as *mut Operator);
    }

    #[inline]
    pub unsafe fn construct_create_bound_function_parameters(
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
        parameter: CreateBoundFunctionParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CREATE_BOUND_FUNCTION_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_create_bound_function_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CreateBoundFunctionParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_create_bound_function_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CreateBoundFunctionParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CreateCollectionIteratorParameters> {
    #[inline]
    pub unsafe fn destroy_create_collection_iterator_parameters(this: *mut Self) {
        Operator::destroy(this as *mut Operator);
    }

    #[inline]
    pub unsafe fn construct_create_collection_iterator_parameters(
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
        parameter: CreateCollectionIteratorParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CREATE_COLLECTION_ITERATOR_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_create_collection_iterator_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CreateCollectionIteratorParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_create_collection_iterator_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CreateCollectionIteratorParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CreateFunctionContextParameters> {
    #[inline]
    pub unsafe fn destroy_create_function_context_parameters(this: *mut Self) {
        Operator::destroy(this as *mut Operator);
    }

    #[inline]
    pub unsafe fn construct_create_function_context_parameters(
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
        parameter: CreateFunctionContextParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CREATE_FUNCTION_CONTEXT_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_create_function_context_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CreateFunctionContextParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_create_function_context_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CreateFunctionContextParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CreateGeneratorObjectParameters> {
    #[inline]
    pub unsafe fn destroy_create_generator_object_parameters(this: *mut Self) {
        Operator::destroy(this as *mut Operator);
    }

    #[inline]
    pub unsafe fn construct_create_generator_object_parameters(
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
        parameter: CreateGeneratorObjectParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CREATE_GENERATOR_OBJECT_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_create_generator_object_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CreateGeneratorObjectParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_create_generator_object_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CreateGeneratorObjectParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<CreateLiteralParameters> {
    #[inline]
    pub unsafe fn destroy_create_literal_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_create_literal_parameters(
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
        parameter: CreateLiteralParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_CREATE_LITERAL_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_create_literal_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<CreateLiteralParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_create_literal_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<CreateLiteralParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<DefineNamedOwnPropertyParameters> {
    #[inline]
    pub unsafe fn destroy_define_named_own_property_parameters(this: *mut Self) {
        Operator::destroy(this as *mut Operator);
    }

    #[inline]
    pub unsafe fn construct_define_named_own_property_parameters(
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
        parameter: DefineNamedOwnPropertyParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_DEFINE_NAMED_OWN_PROPERTY_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_define_named_own_property_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<DefineNamedOwnPropertyParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_define_named_own_property_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<DefineNamedOwnPropertyParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<DeoptimizeParameters> {
    #[inline]
    pub unsafe fn destroy_deoptimize_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_deoptimize_parameters(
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
        parameter: DeoptimizeParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_DEOPTIMIZE_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_deoptimize_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<DeoptimizeParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_deoptimize_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<DeoptimizeParameters> { _empty: 0, _of: std::marker::PhantomData }.call_5(Self::parameter(this)),
        )
    }
}

impl Operator1<ElementAccess> {
    #[inline]
    pub unsafe fn destroy_element_access(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_element_access(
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
        parameter: ElementAccess,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_ELEMENT_ACCESS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_element_access(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ElementAccess> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_element_access(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ElementAccess> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<ElementsTransition> {
    #[inline]
    pub unsafe fn destroy_elements_transition(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_elements_transition(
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
        parameter: ElementsTransition,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_ELEMENTS_TRANSITION_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_elements_transition(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ElementsTransition> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_elements_transition(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ElementsTransition> { _empty: 0, _of: std::marker::PhantomData }.call_5(Self::parameter(this)),
        )
    }
}

impl Operator1<ElementsTransitionWithMultipleSources> {
    #[inline]
    pub unsafe fn destroy_elements_transition_with_multiple_sources(this: *mut Self) {
        Operator::destroy(this as *mut Operator);
    }

    #[inline]
    pub unsafe fn construct_elements_transition_with_multiple_sources(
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
        parameter: ElementsTransitionWithMultipleSources,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_ELEMENTS_TRANSITION_WITH_MULTIPLE_SOURCES_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_elements_transition_with_multiple_sources(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ElementsTransitionWithMultipleSources> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_elements_transition_with_multiple_sources(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ElementsTransitionWithMultipleSources> { _empty: 0, _of: std::marker::PhantomData }
                .call_5(Self::parameter(this)),
        )
    }
}

impl Operator1<EmbeddedHintParameter> {
    #[inline]
    pub unsafe fn destroy_embedded_hint_parameter(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_embedded_hint_parameter(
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
        parameter: EmbeddedHintParameter,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_EMBEDDED_HINT_PARAMETER_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_embedded_hint_parameter(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<EmbeddedHintParameter> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_embedded_hint_parameter(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<EmbeddedHintParameter> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<ExitMachineGraphParameters> {
    #[inline]
    pub unsafe fn destroy_exit_machine_graph_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_exit_machine_graph_parameters(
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
        parameter: ExitMachineGraphParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_EXIT_MACHINE_GRAPH_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_exit_machine_graph_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ExitMachineGraphParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_exit_machine_graph_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ExitMachineGraphParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<FastApiCallParameters> {
    #[inline]
    pub unsafe fn destroy_fast_api_call_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_fast_api_call_parameters(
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
        parameter: FastApiCallParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_FAST_API_CALL_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_fast_api_call_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<FastApiCallParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_fast_api_call_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<FastApiCallParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<FeedbackParameter> {
    #[inline]
    pub unsafe fn destroy_feedback_parameter(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_feedback_parameter(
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
        parameter: FeedbackParameter,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_FEEDBACK_PARAMETER_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_feedback_parameter(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<FeedbackParameter> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_feedback_parameter(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<FeedbackParameter> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<FeedbackSource> {
    #[inline]
    pub unsafe fn destroy_feedback_source(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_feedback_source(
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
        parameter: FeedbackSource,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_FEEDBACK_SOURCE_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_feedback_source(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<FeedbackSource> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_feedback_source(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<FeedbackSource> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<FieldAccess> {
    #[inline]
    pub unsafe fn destroy_field_access(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_field_access(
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
        parameter: FieldAccess,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_FIELD_ACCESS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_field_access(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<FieldAccess> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_field_access(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<FieldAccess> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn print_to_impl_field_access(this: *const Self, os: *mut ostream, verbose: PrintVerbosity) {
        print_str(os, Operator::mnemonic(this as *const Operator));
        Self::print_parameter_2(this, os, verbose);
    }
}

impl Operator1<ForInParameters> {
    #[inline]
    pub unsafe fn destroy_for_in_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_for_in_parameters(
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
        parameter: ForInParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_FOR_IN_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_for_in_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ForInParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_for_in_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ForInParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<ForOfNextParameters> {
    #[inline]
    pub unsafe fn destroy_for_of_next_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_for_of_next_parameters(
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
        parameter: ForOfNextParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_FOR_OF_NEXT_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_for_of_next_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ForOfNextParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_for_of_next_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ForOfNextParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<FrameStateInfo> {
    #[inline]
    pub unsafe fn destroy_frame_state_info(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_frame_state_info(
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
        parameter: FrameStateInfo,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_FRAME_STATE_INFO_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_frame_state_info(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<FrameStateInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_frame_state_info(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<FrameStateInfo> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<GetIteratorParameters> {
    #[inline]
    pub unsafe fn destroy_get_iterator_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_get_iterator_parameters(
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
        parameter: GetIteratorParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_GET_ITERATOR_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_get_iterator_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<GetIteratorParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_get_iterator_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<GetIteratorParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<GetTemplateObjectParameters> {
    #[inline]
    pub unsafe fn destroy_get_template_object_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_get_template_object_parameters(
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
        parameter: GetTemplateObjectParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_GET_TEMPLATE_OBJECT_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_get_template_object_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<GetTemplateObjectParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_get_template_object_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<GetTemplateObjectParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<GrowFastElementsParameters> {
    #[inline]
    pub unsafe fn destroy_grow_fast_elements_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_grow_fast_elements_parameters(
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
        parameter: GrowFastElementsParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_GROW_FAST_ELEMENTS_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_grow_fast_elements_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<GrowFastElementsParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_grow_fast_elements_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<GrowFastElementsParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<IfValueParameters> {
    #[inline]
    pub unsafe fn destroy_if_value_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_if_value_parameters(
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
        parameter: IfValueParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_IF_VALUE_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_if_value_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<IfValueParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_if_value_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<IfValueParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<JSWasmCallParameters> {
    #[inline]
    pub unsafe fn destroy_js_wasm_call_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_js_wasm_call_parameters(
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
        parameter: JSWasmCallParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_JS_WASM_CALL_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_js_wasm_call_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<JSWasmCallParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_js_wasm_call_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<JSWasmCallParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<LoadDictionaryFieldParameters> {
    #[inline]
    pub unsafe fn destroy_load_dictionary_field_parameters(this: *mut Self) {
        Operator::destroy(this as *mut Operator);
    }

    #[inline]
    pub unsafe fn construct_load_dictionary_field_parameters(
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
        parameter: LoadDictionaryFieldParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_LOAD_DICTIONARY_FIELD_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_load_dictionary_field_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<LoadDictionaryFieldParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_load_dictionary_field_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<LoadDictionaryFieldParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<LoadGlobalParameters> {
    #[inline]
    pub unsafe fn destroy_load_global_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_load_global_parameters(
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
        parameter: LoadGlobalParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_LOAD_GLOBAL_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_load_global_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<LoadGlobalParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_load_global_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<LoadGlobalParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<LoadLaneParameters> {
    #[inline]
    pub unsafe fn destroy_load_lane_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_load_lane_parameters(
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
        parameter: LoadLaneParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_LOAD_LANE_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_load_lane_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<LoadLaneParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_load_lane_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<LoadLaneParameters> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<LoadTransformParameters> {
    #[inline]
    pub unsafe fn destroy_load_transform_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_load_transform_parameters(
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
        parameter: LoadTransformParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_LOAD_TRANSFORM_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_load_transform_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<LoadTransformParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_load_transform_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<LoadTransformParameters> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<LoadTrustedPointerParameters> {
    #[inline]
    pub unsafe fn destroy_load_trusted_pointer_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_load_trusted_pointer_parameters(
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
        parameter: LoadTrustedPointerParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_LOAD_TRUSTED_POINTER_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_load_trusted_pointer_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<LoadTrustedPointerParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_load_trusted_pointer_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<LoadTrustedPointerParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<NamedAccess> {
    #[inline]
    pub unsafe fn destroy_named_access(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_named_access(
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
        parameter: NamedAccess,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_NAMED_ACCESS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_named_access(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<NamedAccess> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_named_access(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<NamedAccess> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<NewArgumentsElementsParameters> {
    #[inline]
    pub unsafe fn destroy_new_arguments_elements_parameters(this: *mut Self) {
        Operator::destroy(this as *mut Operator);
    }

    #[inline]
    pub unsafe fn construct_new_arguments_elements_parameters(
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
        parameter: NewArgumentsElementsParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_NEW_ARGUMENTS_ELEMENTS_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_new_arguments_elements_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<NewArgumentsElementsParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_new_arguments_elements_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<NewArgumentsElementsParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<NumberOperationHint> {
    #[inline]
    pub unsafe fn destroy_number_operation_hint(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_number_operation_hint(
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
        parameter: NumberOperationHint,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_NUMBER_OPERATION_HINT_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_number_operation_hint(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<NumberOperationHint> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_number_operation_hint(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<NumberOperationHint> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<NumberOperationParameters> {
    #[inline]
    pub unsafe fn destroy_number_operation_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_number_operation_parameters(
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
        parameter: NumberOperationParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_NUMBER_OPERATION_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_number_operation_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<NumberOperationParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_number_operation_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<NumberOperationParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<ObjectAccess> {
    #[inline]
    pub unsafe fn destroy_object_access(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_object_access(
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
        parameter: ObjectAccess,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_OBJECT_ACCESS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_object_access(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ObjectAccess> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_object_access(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ObjectAccess> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<ObjectStateInfo> {
    #[inline]
    pub unsafe fn destroy_object_state_info(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_object_state_info(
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
        parameter: ObjectStateInfo,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_OBJECT_STATE_INFO_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_object_state_info(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ObjectStateInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_object_state_info(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ObjectStateInfo> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<ParameterInfo> {
    #[inline]
    pub unsafe fn destroy_parameter_info(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_parameter_info(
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
        parameter: ParameterInfo,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_PARAMETER_INFO_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_parameter_info(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ParameterInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_parameter_info(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ParameterInfo> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<PropertyAccess> {
    #[inline]
    pub unsafe fn destroy_property_access(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_property_access(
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
        parameter: PropertyAccess,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_PROPERTY_ACCESS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_property_access(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<PropertyAccess> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_property_access(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<PropertyAccess> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<RegionObservability> {
    #[inline]
    pub unsafe fn destroy_region_observability(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_region_observability(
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
        parameter: RegionObservability,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_REGION_OBSERVABILITY_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_region_observability(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<RegionObservability> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_region_observability(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<RegionObservability> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<RelocatablePtrConstantInfo> {
    #[inline]
    pub unsafe fn destroy_relocatable_ptr_constant_info(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_relocatable_ptr_constant_info(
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
        parameter: RelocatablePtrConstantInfo,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_RELOCATABLE_PTR_CONSTANT_INFO_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_relocatable_ptr_constant_info(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<RelocatablePtrConstantInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_relocatable_ptr_constant_info(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<RelocatablePtrConstantInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<SLVerifierHintParameters> {
    #[inline]
    pub unsafe fn destroy_sl_verifier_hint_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_sl_verifier_hint_parameters(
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
        parameter: SLVerifierHintParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_SL_VERIFIER_HINT_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_sl_verifier_hint_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<SLVerifierHintParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_sl_verifier_hint_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<SLVerifierHintParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<ScopeInfoRef> {
    #[inline]
    pub unsafe fn destroy_scope_info_ref(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_scope_info_ref(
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
        parameter: ScopeInfoRef,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_SCOPE_INFO_REF_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_scope_info_ref(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ScopeInfoRef> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_scope_info_ref(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ScopeInfoRef> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<SelectParameters> {
    #[inline]
    pub unsafe fn destroy_select_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_select_parameters(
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
        parameter: SelectParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_SELECT_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_select_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<SelectParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_select_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<SelectParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<SetPrototypePropertiesParameters> {
    #[inline]
    pub unsafe fn destroy_set_prototype_properties_parameters(this: *mut Self) {
        Operator::destroy(this as *mut Operator);
    }

    #[inline]
    pub unsafe fn construct_set_prototype_properties_parameters(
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
        parameter: SetPrototypePropertiesParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_SET_PROTOTYPE_PROPERTIES_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_set_prototype_properties_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<SetPrototypePropertiesParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_set_prototype_properties_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<SetPrototypePropertiesParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<SharedFunctionInfoRef> {
    #[inline]
    pub unsafe fn destroy_shared_function_info_ref(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_shared_function_info_ref(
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
        parameter: SharedFunctionInfoRef,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_SHARED_FUNCTION_INFO_REF_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_shared_function_info_ref(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<SharedFunctionInfoRef> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_shared_function_info_ref(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<SharedFunctionInfoRef> { _empty: 0, _of: std::marker::PhantomData }.call_7(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn print_parameter_shared_function_info_ref(
        this: *const Self,
        os: *mut ostream,
        verbose: PrintVerbosity,
    ) {
        print_str(print_object_ref(print_str(os, c"[".as_ptr()), (*Self::parameter(this)).base.base), c"]".as_ptr());
    }

    #[inline]
    pub unsafe fn print_to_impl_shared_function_info_ref(this: *const Self, os: *mut ostream, verbose: PrintVerbosity) {
        print_str(os, Operator::mnemonic(this as *const Operator));
        Self::print_parameter_shared_function_info_ref(this, os, verbose);
    }
}

impl Operator1<ShiftKind> {
    #[inline]
    pub unsafe fn destroy_shift_kind(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_shift_kind(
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
        parameter: ShiftKind,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_SHIFT_KIND_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_shift_kind(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ShiftKind> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_shift_kind(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ShiftKind> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<S128ImmediateParameter> {
    #[inline]
    pub unsafe fn destroy_s128_immediate_parameter(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_s128_immediate_parameter(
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
        parameter: S128ImmediateParameter,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_S128_IMMEDIATE_PARAMETER_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_s128_immediate_parameter(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<S128ImmediateParameter> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_s128_immediate_parameter(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<S128ImmediateParameter> { _empty: 0, _of: std::marker::PhantomData }
                .call_s128_immediate_parameter(Self::parameter(this)),
        )
    }

    #[inline]
    pub unsafe fn print_parameter_s128_immediate_parameter(
        this: *const Self,
        os: *mut ostream,
        verbose: PrintVerbosity,
    ) {
        print_str(print_s128_immediate_parameter(print_str(os, c"[".as_ptr()), Self::parameter(this)), c"]".as_ptr());
    }

    #[inline]
    pub unsafe fn print_to_impl_s128_immediate_parameter(this: *const Self, os: *mut ostream, verbose: PrintVerbosity) {
        print_str(os, Operator::mnemonic(this as *const Operator));
        Self::print_parameter_s128_immediate_parameter(this, os, verbose);
    }
}

impl Operator1<SparseInputMask> {
    #[inline]
    pub unsafe fn destroy_sparse_input_mask(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_sparse_input_mask(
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
        parameter: SparseInputMask,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_SPARSE_INPUT_MASK_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_sparse_input_mask(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<SparseInputMask> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_sparse_input_mask(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<SparseInputMask> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<SpeculativeBigIntAsNParameters> {
    #[inline]
    pub unsafe fn destroy_speculative_bigint_as_n_parameters(this: *mut Self) {
        Operator::destroy(this as *mut Operator);
    }

    #[inline]
    pub unsafe fn construct_speculative_bigint_as_n_parameters(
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
        parameter: SpeculativeBigIntAsNParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_SPECULATIVE_BIGINT_AS_N_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_speculative_bigint_as_n_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<SpeculativeBigIntAsNParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_speculative_bigint_as_n_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<SpeculativeBigIntAsNParameters> { _empty: 0, _of: std::marker::PhantomData }
                .call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<StackCheckKind> {
    #[inline]
    pub unsafe fn destroy_stack_check_kind(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_stack_check_kind(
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
        parameter: StackCheckKind,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_STACK_CHECK_KIND_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_stack_check_kind(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<StackCheckKind> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_stack_check_kind(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<StackCheckKind> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<StackSlotRepresentation> {
    #[inline]
    pub unsafe fn destroy_stack_slot_representation(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_stack_slot_representation(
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
        parameter: StackSlotRepresentation,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_STACK_SLOT_REPRESENTATION_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_stack_slot_representation(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<StackSlotRepresentation> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_stack_slot_representation(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<StackSlotRepresentation> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<StoreGlobalParameters> {
    #[inline]
    pub unsafe fn destroy_store_global_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_store_global_parameters(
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
        parameter: StoreGlobalParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_STORE_GLOBAL_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_store_global_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<StoreGlobalParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_store_global_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<StoreGlobalParameters> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<StoreLaneParameters> {
    #[inline]
    pub unsafe fn destroy_store_lane_parameters(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_store_lane_parameters(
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
        parameter: StoreLaneParameters,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_STORE_LANE_PARAMETERS_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_store_lane_parameters(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<StoreLaneParameters> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_store_lane_parameters(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<StoreLaneParameters> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<StorePairRepresentation> {
    #[inline]
    pub unsafe fn destroy_store_pair_representation(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_store_pair_representation(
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
        parameter: StorePairRepresentation,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_STORE_PAIR_REPRESENTATION_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_store_pair_representation(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<StorePairRepresentation> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_store_pair_representation(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<StorePairRepresentation> { _empty: 0, _of: std::marker::PhantomData }
                .call_store_pair_representation(Self::parameter(this)),
        )
    }
}

impl Operator1<StoreRepresentation> {
    #[inline]
    pub unsafe fn destroy_store_representation(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_store_representation(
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
        parameter: StoreRepresentation,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_STORE_REPRESENTATION_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_store_representation(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<StoreRepresentation> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_store_representation(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<StoreRepresentation> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<ToObjectMode> {
    #[inline]
    pub unsafe fn destroy_to_object_mode(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_to_object_mode(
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
        parameter: ToObjectMode,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_TO_OBJECT_MODE_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_to_object_mode(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ToObjectMode> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_to_object_mode(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ToObjectMode> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<TruncateKind> {
    #[inline]
    pub unsafe fn destroy_truncate_kind(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_truncate_kind(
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
        parameter: TruncateKind,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_TRUNCATE_KIND_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_truncate_kind(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<TruncateKind> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_truncate_kind(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<TruncateKind> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<Type> {
    #[inline]
    pub unsafe fn destroy_type(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_type(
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
        parameter: Type,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_TYPE_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_type(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<Type> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_type(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<Type> { _empty: 0, _of: std::marker::PhantomData }.call(*Self::parameter(this)),
        )
    }
}

impl Operator1<TypedObjectStateInfo> {
    #[inline]
    pub unsafe fn destroy_typed_object_state_info(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_typed_object_state_info(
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
        parameter: TypedObjectStateInfo,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_TYPED_OBJECT_STATE_INFO_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_typed_object_state_info(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<TypedObjectStateInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_typed_object_state_info(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<TypedObjectStateInfo> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<TypedStateValueInfo> {
    #[inline]
    pub unsafe fn destroy_typed_state_value_info(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_typed_state_value_info(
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
        parameter: TypedStateValueInfo,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_TYPED_STATE_VALUE_INFO_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_typed_state_value_info(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<TypedStateValueInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_typed_state_value_info(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<TypedStateValueInfo> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<UseInfo> {
    #[inline]
    pub unsafe fn destroy_use_info(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_use_info(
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
        parameter: UseInfo,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_USE_INFO_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_use_info(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<UseInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_use_info(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<UseInfo> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<WasmElementInfo> {
    #[inline]
    pub unsafe fn destroy_wasm_element_info(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_wasm_element_info(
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
        parameter: WasmElementInfo,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_WASM_ELEMENT_INFO_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_wasm_element_info(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<WasmElementInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_wasm_element_info(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<WasmElementInfo> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<WasmFieldInfo> {
    #[inline]
    pub unsafe fn destroy_wasm_field_info(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_wasm_field_info(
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
        parameter: WasmFieldInfo,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_WASM_FIELD_INFO_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_wasm_field_info(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<WasmFieldInfo> { _empty: 0, _of: std::marker::PhantomData }
            .call(Self::parameter(this), Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_wasm_field_info(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<WasmFieldInfo> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<WasmTypeCheckConfig> {
    #[inline]
    pub unsafe fn destroy_wasm_type_check_config(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_wasm_type_check_config(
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
        parameter: WasmTypeCheckConfig,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_WASM_TYPE_CHECK_CONFIG_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_wasm_type_check_config(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<WasmTypeCheckConfig> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_wasm_type_check_config(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<WasmTypeCheckConfig> { _empty: 0, _of: std::marker::PhantomData }.call_2(Self::parameter(this)),
        )
    }
}

impl Operator1<ValueType> {
    #[inline]
    pub unsafe fn destroy_value_type(this: *mut Self) { Operator::destroy(this as *mut Operator); }

    #[inline]
    pub unsafe fn construct_value_type(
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
        parameter: ValueType,
    ) {
        Operator::construct(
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
        (*this).base.vptr = rt::table!(OPERATOR1_VALUE_TYPE_VTABLE);
        (*this).parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals_value_type(this: *const Self, other: *const Operator) -> bool {
        if Operator::opcode(this as *const Operator) != Operator::opcode(other) {
            return false;
        }
        equal_to::<ValueType> { _empty: 0, _of: std::marker::PhantomData }
            .call(*Self::parameter(this), *Self::parameter(Self::cast(other)))
    }

    #[inline]
    pub unsafe fn hash_code_value_type(this: *const Self) -> usize {
        hash_combine::<u16, usize, u16, usize>(
            Operator::opcode(this as *const Operator),
            hash::<ValueType> { _empty: 0, _of: std::marker::PhantomData }.call_3::<ValueType>(*Self::parameter(this)),
        )
    }
}

/// A templatized implementation of Operator that has one static parameter of
/// type {T} with the proper default equality and hashing functions.
pub static OPERATOR1_BOOL_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<bool>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<bool, OpEqualTo<bool>, OpHash<bool>> {
        destroy: <Operator1<bool>>::destroy_bool,
        delete: |p0| unsafe {
            <Operator1<bool>>::destroy_bool(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<bool>>());
        },
        equals: <Operator1<bool>>::equals_bool,
        hash_code: <Operator1<bool>>::hash_code_bool,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<bool>>::print_to_impl_ostream_2(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<bool>>::print_parameter_ostream_2(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_STR_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<*const i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<*const i8, OpEqualTo<*const i8>, OpHash<*const i8>> {
        destroy: <Operator1<*const i8>>::destroy_str,
        delete: |p0| unsafe {
            <Operator1<*const i8>>::destroy_str(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<*const i8>>());
        },
        equals: <Operator1<*const i8>>::equals_str,
        hash_code: <Operator1<*const i8>>::hash_code_str,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<*const i8>>::print_to_impl_ostream_3::<CharTraitsI8>(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<*const i8>>::print_parameter_ostream_3::<CharTraitsI8>(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_CALL_DESCRIPTOR_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<*const CallDescriptor>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<
            *const CallDescriptor,
            OpEqualTo<*const CallDescriptor>,
            OpHash<*const CallDescriptor>,
        > {
            destroy: <Operator1<*const CallDescriptor>>::destroy_call_descriptor,
            delete: |p0| unsafe {
                <Operator1<*const CallDescriptor>>::destroy_call_descriptor(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<*const CallDescriptor>>());
            },
            equals: <Operator1<*const CallDescriptor>>::equals_call_descriptor,
            hash_code: <Operator1<*const CallDescriptor>>::hash_code_call_descriptor,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<*const CallDescriptor>>::print_to_impl_call_descriptor(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<*const CallDescriptor>>::print_parameter_ostream_4(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_ARRAY_TYPE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<*const ArrayType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<*const ArrayType, OpEqualTo<*const ArrayType>, OpHash<*const ArrayType>> {
            destroy: <Operator1<*const ArrayType>>::destroy_array_type,
            delete: |p0| unsafe {
                <Operator1<*const ArrayType>>::destroy_array_type(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<*const ArrayType>>());
            },
            equals: <Operator1<*const ArrayType>>::equals_array_type,
            hash_code: <Operator1<*const ArrayType>>::hash_code_array_type,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<*const ArrayType>>::print_to_impl_array_type(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<*const ArrayType>>::print_parameter_ostream_4(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_F64_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<f64, OpEqualToF64, OpHashF64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<f64, OpEqualToF64, OpHashF64> {
            destroy: Operator1::<f64, OpEqualToF64, OpHashF64>::destroy_f64,
            delete: |p0| unsafe {
                Operator1::<f64, OpEqualToF64, OpHashF64>::destroy_f64(p0);
                ZoneObject::operator_delete(
                    p0 as *mut rt::c_void,
                    size_of::<Operator1<f64, OpEqualToF64, OpHashF64>>(),
                );
            },
            equals: Operator1::<f64, OpEqualToF64, OpHashF64>::equals_f64,
            hash_code: Operator1::<f64, OpEqualToF64, OpHashF64>::hash_code_f64,
            print_to_impl: |p0, p1, p2| unsafe {
                Operator1::<f64, OpEqualToF64, OpHashF64>::print_to_impl_ostream_2(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Operator1::<f64, OpEqualToF64, OpHashF64>::print_parameter_ostream_2(
                    p0,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_F32_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<f32, OpEqualToF32, OpHashF32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<f32, OpEqualToF32, OpHashF32> {
            destroy: Operator1::<f32, OpEqualToF32, OpHashF32>::destroy_f32,
            delete: |p0| unsafe {
                Operator1::<f32, OpEqualToF32, OpHashF32>::destroy_f32(p0);
                ZoneObject::operator_delete(
                    p0 as *mut rt::c_void,
                    size_of::<Operator1<f32, OpEqualToF32, OpHashF32>>(),
                );
            },
            equals: Operator1::<f32, OpEqualToF32, OpHashF32>::equals_f32,
            hash_code: Operator1::<f32, OpEqualToF32, OpHashF32>::hash_code_f32,
            print_to_impl: |p0, p1, p2| unsafe {
                Operator1::<f32, OpEqualToF32, OpHashF32>::print_to_impl_ostream_2(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Operator1::<f32, OpEqualToF32, OpHashF32>::print_parameter_ostream_2(
                    p0,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_I32_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<i32, OpEqualTo<i32>, OpHash<i32>> {
        destroy: <Operator1<i32>>::destroy_i32,
        delete: |p0| unsafe {
            <Operator1<i32>>::destroy_i32(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<i32>>());
        },
        equals: <Operator1<i32>>::equals_i32,
        hash_code: <Operator1<i32>>::hash_code_i32,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl_ostream_2(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter_ostream_2(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_ISIZE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<isize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<isize, OpEqualTo<isize>, OpHash<isize>> {
        destroy: <Operator1<isize>>::destroy_isize,
        delete: |p0| unsafe {
            <Operator1<isize>>::destroy_isize(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<isize>>());
        },
        equals: <Operator1<isize>>::equals_isize,
        hash_code: <Operator1<isize>>::hash_code_isize,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<isize>>::print_to_impl_ostream_2(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<isize>>::print_parameter_ostream_2(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_U32_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<u32, OpEqualTo<u32>, OpHash<u32>> {
        destroy: <Operator1<u32>>::destroy_u32,
        delete: |p0| unsafe {
            <Operator1<u32>>::destroy_u32(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<u32>>());
        },
        equals: <Operator1<u32>>::equals_u32,
        hash_code: <Operator1<u32>>::hash_code_u32,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<u32>>::print_to_impl_ostream_2(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<u32>>::print_parameter_ostream_2(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_USIZE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<usize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<usize, OpEqualTo<usize>, OpHash<usize>> {
        destroy: <Operator1<usize>>::destroy_usize,
        delete: |p0| unsafe {
            <Operator1<usize>>::destroy_usize(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<usize>>());
        },
        equals: <Operator1<usize>>::equals_usize,
        hash_code: <Operator1<usize>>::hash_code_usize,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<usize>>::print_to_impl_ostream_2(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<usize>>::print_parameter_ostream_2(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_ATOMIC_MEMORY_ORDER_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<AtomicMemoryOrder>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<AtomicMemoryOrder, OpEqualTo<AtomicMemoryOrder>, OpHash<AtomicMemoryOrder>> {
            destroy: <Operator1<AtomicMemoryOrder>>::destroy_atomic_memory_order,
            delete: |p0| unsafe {
                <Operator1<AtomicMemoryOrder>>::destroy_atomic_memory_order(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<AtomicMemoryOrder>>());
            },
            equals: <Operator1<AtomicMemoryOrder>>::equals_atomic_memory_order,
            hash_code: <Operator1<AtomicMemoryOrder>>::hash_code_atomic_memory_order,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<AtomicMemoryOrder>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<AtomicMemoryOrder>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_BRANCH_HINT_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<BranchHint>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<BranchHint, OpEqualTo<BranchHint>, OpHash<BranchHint>> {
            destroy: <Operator1<BranchHint>>::destroy_branch_hint,
            delete: |p0| unsafe {
                <Operator1<BranchHint>>::destroy_branch_hint(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<BranchHint>>());
            },
            equals: <Operator1<BranchHint>>::equals_branch_hint,
            hash_code: <Operator1<BranchHint>>::hash_code_branch_hint,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<BranchHint>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<BranchHint>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_CONVERT_RECEIVER_MODE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ConvertReceiverMode>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<ConvertReceiverMode, OpEqualTo<ConvertReceiverMode>, OpHash<ConvertReceiverMode>> {
            destroy: <Operator1<ConvertReceiverMode>>::destroy_convert_receiver_mode,
            delete: |p0| unsafe {
                <Operator1<ConvertReceiverMode>>::destroy_convert_receiver_mode(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ConvertReceiverMode>>());
            },
            equals: <Operator1<ConvertReceiverMode>>::equals_convert_receiver_mode,
            hash_code: <Operator1<ConvertReceiverMode>>::hash_code_convert_receiver_mode,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ConvertReceiverMode>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ConvertReceiverMode>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_CREATE_ARGUMENTS_TYPE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CreateArgumentsType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<CreateArgumentsType, OpEqualTo<CreateArgumentsType>, OpHash<CreateArgumentsType>> {
            destroy: <Operator1<CreateArgumentsType>>::destroy_create_arguments_type,
            delete: |p0| unsafe {
                <Operator1<CreateArgumentsType>>::destroy_create_arguments_type(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CreateArgumentsType>>());
            },
            equals: <Operator1<CreateArgumentsType>>::equals_create_arguments_type,
            hash_code: <Operator1<CreateArgumentsType>>::hash_code_create_arguments_type,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<CreateArgumentsType>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<CreateArgumentsType>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_ELEMENTS_KIND_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ElementsKind>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<ElementsKind, OpEqualTo<ElementsKind>, OpHash<ElementsKind>> {
            destroy: <Operator1<ElementsKind>>::destroy_elements_kind,
            delete: |p0| unsafe {
                <Operator1<ElementsKind>>::destroy_elements_kind(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ElementsKind>>());
            },
            equals: <Operator1<ElementsKind>>::equals_elements_kind,
            hash_code: <Operator1<ElementsKind>>::hash_code_elements_kind,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ElementsKind>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ElementsKind>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_EXTERNAL_ARRAY_TYPE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<u32, OpEqualTo<u32>, OpHash<u32>> {
            destroy: <Operator1<u32>>::destroy_external_array_type,
            delete: |p0| unsafe {
                <Operator1<u32>>::destroy_external_array_type(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<u32>>());
            },
            equals: <Operator1<u32>>::equals_external_array_type,
            hash_code: <Operator1<u32>>::hash_code_external_array_type,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<u32>>::print_to_impl_external_array_type(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<u32>>::print_parameter_external_array_type(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_EXTERNAL_REFERENCE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ExternalReference>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<ExternalReference, OpEqualTo<ExternalReference>, OpHash<ExternalReference>> {
            destroy: <Operator1<ExternalReference>>::destroy_external_reference,
            delete: |p0| unsafe {
                <Operator1<ExternalReference>>::destroy_external_reference(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ExternalReference>>());
            },
            equals: <Operator1<ExternalReference>>::equals_external_reference,
            hash_code: <Operator1<ExternalReference>>::hash_code_external_reference,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ExternalReference>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ExternalReference>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_FLOAT64_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<Float64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<Float64, OpEqualTo<Float64>, OpHash<Float64>> {
            destroy: <Operator1<Float64>>::destroy_float64,
            delete: |p0| unsafe {
                <Operator1<Float64>>::destroy_float64(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<Float64>>());
            },
            equals: <Operator1<Float64>>::equals_float64,
            hash_code: <Operator1<Float64>>::hash_code_float64,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<Float64>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<Float64>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_FEEDBACK_CELL_VTABLE: rt::Const<(rt::VTable<Operator1VtableFeedbackCell>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1VtableFeedbackCell {
            destroy: Operator1FeedbackCell::destroy_feedback_cell,
            delete: |p0| unsafe {
                Operator1FeedbackCell::destroy_feedback_cell(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1FeedbackCell>());
            },
            equals: Operator1FeedbackCell::equals_feedback_cell,
            hash_code: Operator1FeedbackCell::hash_code_feedback_cell,
            print_to_impl: |p0, p1, p2| unsafe {
                Operator1FeedbackCell::print_to_impl_ostream_3::<FeedbackCell>(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Operator1FeedbackCell::print_parameter_ostream_3::<FeedbackCell>(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_HEAP_OBJECT_VTABLE: rt::Const<(rt::VTable<Operator1VtableHeapObject>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1VtableHeapObject {
            destroy: Operator1HeapObject::destroy_heap_object,
            delete: |p0| unsafe {
                Operator1HeapObject::destroy_heap_object(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1HeapObject>());
            },
            equals: Operator1HeapObject::equals_heap_object,
            hash_code: Operator1HeapObject::hash_code_heap_object,
            print_to_impl: |p0, p1, p2| unsafe {
                Operator1HeapObject::print_to_impl_ostream_3::<HeapObject>(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Operator1HeapObject::print_parameter_ostream_3::<HeapObject>(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_MACHINE_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<MachineRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<
            MachineRepresentation,
            OpEqualTo<MachineRepresentation>,
            OpHash<MachineRepresentation>,
        > {
            destroy: <Operator1<MachineRepresentation>>::destroy_machine_representation,
            delete: |p0| unsafe {
                <Operator1<MachineRepresentation>>::destroy_machine_representation(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<MachineRepresentation>>());
            },
            equals: <Operator1<MachineRepresentation>>::equals_machine_representation,
            hash_code: <Operator1<MachineRepresentation>>::hash_code_machine_representation,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_MACHINE_TYPE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<MachineType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<MachineType, OpEqualTo<MachineType>, OpHash<MachineType>> {
            destroy: <Operator1<MachineType>>::destroy_machine_type,
            delete: |p0| unsafe {
                <Operator1<MachineType>>::destroy_machine_type(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<MachineType>>());
            },
            equals: <Operator1<MachineType>>::equals_machine_type,
            hash_code: <Operator1<MachineType>>::hash_code_machine_type,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<MachineType>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<MachineType>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_SILENCE_NAN_MODE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<SilenceNanMode>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<SilenceNanMode, OpEqualTo<SilenceNanMode>, OpHash<SilenceNanMode>> {
            destroy: <Operator1<SilenceNanMode>>::destroy_silence_nan_mode,
            delete: |p0| unsafe {
                <Operator1<SilenceNanMode>>::destroy_silence_nan_mode(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<SilenceNanMode>>());
            },
            equals: <Operator1<SilenceNanMode>>::equals_silence_nan_mode,
            hash_code: <Operator1<SilenceNanMode>>::hash_code_silence_nan_mode,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SilenceNanMode>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SilenceNanMode>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_MAP_REF_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ZoneCompactSet<MapRef>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<
            ZoneCompactSet<MapRef>,
            OpEqualTo<ZoneCompactSet<MapRef>>,
            OpHash<ZoneCompactSet<MapRef>>,
        > {
            destroy: <Operator1<ZoneCompactSet<MapRef>>>::destroy_map_ref,
            delete: |p0| unsafe {
                <Operator1<ZoneCompactSet<MapRef>>>::destroy_map_ref(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ZoneCompactSet<MapRef>>>());
            },
            equals: <Operator1<ZoneCompactSet<MapRef>>>::equals_map_ref,
            hash_code: <Operator1<ZoneCompactSet<MapRef>>>::hash_code_map_ref,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ZoneCompactSet<MapRef>>>::print_to_impl_ostream_3::<MapRef>(
                    p0,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ZoneCompactSet<MapRef>>>::print_parameter_ostream_3::<MapRef>(
                    p0,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_TRANSITION_AND_STORE_ELEMENT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<TransitionAndStoreElementParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        TransitionAndStoreElementParameters,
        OpEqualTo<TransitionAndStoreElementParameters>,
        OpHash<TransitionAndStoreElementParameters>,
    > {
        destroy: <Operator1<TransitionAndStoreElementParameters>>::destroy_transition_and_store_element_parameters,
        delete: |p0| unsafe {
            <Operator1<TransitionAndStoreElementParameters>>::destroy_transition_and_store_element_parameters(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<Operator1<TransitionAndStoreElementParameters>>(),
            );
        },
        equals: <Operator1<TransitionAndStoreElementParameters>>::equals_transition_and_store_element_parameters,
        hash_code: <Operator1<TransitionAndStoreElementParameters>>::hash_code_transition_and_store_element_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<TransitionAndStoreElementParameters>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<TransitionAndStoreElementParameters>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_TRANSITION_AND_STORE_NON_NUMBER_ELEMENT_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<TransitionAndStoreNonNumberElementParameters>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: Operator1Vtable::<TransitionAndStoreNonNumberElementParameters, OpEqualTo<TransitionAndStoreNonNumberElementParameters>, OpHash<TransitionAndStoreNonNumberElementParameters>> { destroy: <Operator1<TransitionAndStoreNonNumberElementParameters>>::destroy_transition_and_store_non_number_element_parameters, delete: |p0| unsafe {
        <Operator1<TransitionAndStoreNonNumberElementParameters>>::destroy_transition_and_store_non_number_element_parameters(p0);
        ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<TransitionAndStoreNonNumberElementParameters>>());
    }, equals: <Operator1<TransitionAndStoreNonNumberElementParameters>>::equals_transition_and_store_non_number_element_parameters, hash_code: <Operator1<TransitionAndStoreNonNumberElementParameters>>::hash_code_transition_and_store_non_number_element_parameters, print_to_impl: |p0, p1, p2| unsafe { <Operator1<TransitionAndStoreNonNumberElementParameters>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2)) }, print_parameter: |p0, p1, p2| unsafe { <Operator1<TransitionAndStoreNonNumberElementParameters>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2)) }, _of: std::marker::PhantomData } },
));

pub static OPERATOR1_TRANSITION_AND_STORE_NUMBER_ELEMENT_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<TransitionAndStoreNumberElementParameters>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: Operator1Vtable::<TransitionAndStoreNumberElementParameters, OpEqualTo<TransitionAndStoreNumberElementParameters>, OpHash<TransitionAndStoreNumberElementParameters>> { destroy: <Operator1<TransitionAndStoreNumberElementParameters>>::destroy_transition_and_store_number_element_parameters, delete: |p0| unsafe {
        <Operator1<TransitionAndStoreNumberElementParameters>>::destroy_transition_and_store_number_element_parameters(p0);
        ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<TransitionAndStoreNumberElementParameters>>());
    }, equals: <Operator1<TransitionAndStoreNumberElementParameters>>::equals_transition_and_store_number_element_parameters, hash_code: <Operator1<TransitionAndStoreNumberElementParameters>>::hash_code_transition_and_store_number_element_parameters, print_to_impl: |p0, p1, p2| unsafe { <Operator1<TransitionAndStoreNumberElementParameters>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2)) }, print_parameter: |p0, p1, p2| unsafe { <Operator1<TransitionAndStoreNumberElementParameters>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2)) }, _of: std::marker::PhantomData } },
));

pub static OPERATOR1_ALLOCATE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<AllocateParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<AllocateParameters, OpEqualTo<AllocateParameters>, OpHash<AllocateParameters>> {
            destroy: <Operator1<AllocateParameters>>::destroy_allocate_parameters,
            delete: |p0| unsafe {
                <Operator1<AllocateParameters>>::destroy_allocate_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<AllocateParameters>>());
            },
            equals: <Operator1<AllocateParameters>>::equals_allocate_parameters,
            hash_code: <Operator1<AllocateParameters>>::hash_code_allocate_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<AllocateParameters>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<AllocateParameters>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_ASSERT_NOT_NULL_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<AssertNotNullParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        AssertNotNullParameters,
        OpEqualTo<AssertNotNullParameters>,
        OpHash<AssertNotNullParameters>,
    > {
        destroy: <Operator1<AssertNotNullParameters>>::destroy_assert_not_null_parameters,
        delete: |p0| unsafe {
            <Operator1<AssertNotNullParameters>>::destroy_assert_not_null_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<AssertNotNullParameters>>());
        },
        equals: <Operator1<AssertNotNullParameters>>::equals_assert_not_null_parameters,
        hash_code: <Operator1<AssertNotNullParameters>>::hash_code_assert_not_null_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<AssertNotNullParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<AssertNotNullParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_ASSERT_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<AssertParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<AssertParameters, OpEqualTo<AssertParameters>, OpHash<AssertParameters>> {
            destroy: <Operator1<AssertParameters>>::destroy_assert_parameters,
            delete: |p0| unsafe {
                <Operator1<AssertParameters>>::destroy_assert_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<AssertParameters>>());
            },
            equals: <Operator1<AssertParameters>>::equals_assert_parameters,
            hash_code: <Operator1<AssertParameters>>::hash_code_assert_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<AssertParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<AssertParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_ATOMIC_LOAD_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<AtomicLoadParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<AtomicLoadParameters, OpEqualTo<AtomicLoadParameters>, OpHash<AtomicLoadParameters>> {
            destroy: <Operator1<AtomicLoadParameters>>::destroy_atomic_load_parameters,
            delete: |p0| unsafe {
                <Operator1<AtomicLoadParameters>>::destroy_atomic_load_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<AtomicLoadParameters>>());
            },
            equals: <Operator1<AtomicLoadParameters>>::equals_atomic_load_parameters,
            hash_code: <Operator1<AtomicLoadParameters>>::hash_code_atomic_load_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<AtomicLoadParameters>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<AtomicLoadParameters>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_ATOMIC_OP_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<AtomicOpParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<AtomicOpParameters, OpEqualTo<AtomicOpParameters>, OpHash<AtomicOpParameters>> {
            destroy: <Operator1<AtomicOpParameters>>::destroy_atomic_op_parameters,
            delete: |p0| unsafe {
                <Operator1<AtomicOpParameters>>::destroy_atomic_op_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<AtomicOpParameters>>());
            },
            equals: <Operator1<AtomicOpParameters>>::equals_atomic_op_parameters,
            hash_code: <Operator1<AtomicOpParameters>>::hash_code_atomic_op_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<AtomicOpParameters>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<AtomicOpParameters>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_ATOMIC_STORE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<AtomicStoreParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<
            AtomicStoreParameters,
            OpEqualTo<AtomicStoreParameters>,
            OpHash<AtomicStoreParameters>,
        > {
            destroy: <Operator1<AtomicStoreParameters>>::destroy_atomic_store_parameters,
            delete: |p0| unsafe {
                <Operator1<AtomicStoreParameters>>::destroy_atomic_store_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<AtomicStoreParameters>>());
            },
            equals: <Operator1<AtomicStoreParameters>>::equals_atomic_store_parameters,
            hash_code: <Operator1<AtomicStoreParameters>>::hash_code_atomic_store_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<AtomicStoreParameters>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<AtomicStoreParameters>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_BIGINT_OPERATION_HINT_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<BigIntOperationHint>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<BigIntOperationHint, OpEqualTo<BigIntOperationHint>, OpHash<BigIntOperationHint>> {
            destroy: <Operator1<BigIntOperationHint>>::destroy_bigint_operation_hint,
            delete: |p0| unsafe {
                <Operator1<BigIntOperationHint>>::destroy_bigint_operation_hint(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<BigIntOperationHint>>());
            },
            equals: <Operator1<BigIntOperationHint>>::equals_bigint_operation_hint,
            hash_code: <Operator1<BigIntOperationHint>>::hash_code_bigint_operation_hint,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<BigIntOperationHint>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<BigIntOperationHint>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_BIGINT_OPERATION_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<BigIntOperationParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        BigIntOperationParameters,
        OpEqualTo<BigIntOperationParameters>,
        OpHash<BigIntOperationParameters>,
    > {
        destroy: <Operator1<BigIntOperationParameters>>::destroy_bigint_operation_parameters,
        delete: |p0| unsafe {
            <Operator1<BigIntOperationParameters>>::destroy_bigint_operation_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<BigIntOperationParameters>>());
        },
        equals: <Operator1<BigIntOperationParameters>>::equals_bigint_operation_parameters,
        hash_code: <Operator1<BigIntOperationParameters>>::hash_code_bigint_operation_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<BigIntOperationParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<BigIntOperationParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_BRANCH_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<BranchParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<BranchParameters, OpEqualTo<BranchParameters>, OpHash<BranchParameters>> {
            destroy: <Operator1<BranchParameters>>::destroy_branch_parameters,
            delete: |p0| unsafe {
                <Operator1<BranchParameters>>::destroy_branch_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<BranchParameters>>());
            },
            equals: <Operator1<BranchParameters>>::equals_branch_parameters,
            hash_code: <Operator1<BranchParameters>>::hash_code_branch_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<BranchParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<BranchParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_CALL_FORWARD_VARARGS_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CallForwardVarargsParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        CallForwardVarargsParameters,
        OpEqualTo<CallForwardVarargsParameters>,
        OpHash<CallForwardVarargsParameters>,
    > {
        destroy: <Operator1<CallForwardVarargsParameters>>::destroy_call_forward_varargs_parameters,
        delete: |p0| unsafe {
            <Operator1<CallForwardVarargsParameters>>::destroy_call_forward_varargs_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CallForwardVarargsParameters>>());
        },
        equals: <Operator1<CallForwardVarargsParameters>>::equals_call_forward_varargs_parameters,
        hash_code: <Operator1<CallForwardVarargsParameters>>::hash_code_call_forward_varargs_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<CallForwardVarargsParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<CallForwardVarargsParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_CALL_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CallParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<CallParameters, OpEqualTo<CallParameters>, OpHash<CallParameters>> {
            destroy: <Operator1<CallParameters>>::destroy_call_parameters,
            delete: |p0| unsafe {
                <Operator1<CallParameters>>::destroy_call_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CallParameters>>());
            },
            equals: <Operator1<CallParameters>>::equals_call_parameters,
            hash_code: <Operator1<CallParameters>>::hash_code_call_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<CallParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<CallParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_CALL_RUNTIME_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CallRuntimeParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<
            CallRuntimeParameters,
            OpEqualTo<CallRuntimeParameters>,
            OpHash<CallRuntimeParameters>,
        > {
            destroy: <Operator1<CallRuntimeParameters>>::destroy_call_runtime_parameters,
            delete: |p0| unsafe {
                <Operator1<CallRuntimeParameters>>::destroy_call_runtime_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CallRuntimeParameters>>());
            },
            equals: <Operator1<CallRuntimeParameters>>::equals_call_runtime_parameters,
            hash_code: <Operator1<CallRuntimeParameters>>::hash_code_call_runtime_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<CallRuntimeParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<CallRuntimeParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_CHECK_BOUNDS_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CheckBoundsParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<
            CheckBoundsParameters,
            OpEqualTo<CheckBoundsParameters>,
            OpHash<CheckBoundsParameters>,
        > {
            destroy: <Operator1<CheckBoundsParameters>>::destroy_check_bounds_parameters,
            delete: |p0| unsafe {
                <Operator1<CheckBoundsParameters>>::destroy_check_bounds_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckBoundsParameters>>());
            },
            equals: <Operator1<CheckBoundsParameters>>::equals_check_bounds_parameters,
            hash_code: <Operator1<CheckBoundsParameters>>::hash_code_check_bounds_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<CheckBoundsParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<CheckBoundsParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_CHECK_FLOAT64_HOLE_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CheckFloat64HoleParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        CheckFloat64HoleParameters,
        OpEqualTo<CheckFloat64HoleParameters>,
        OpHash<CheckFloat64HoleParameters>,
    > {
        destroy: <Operator1<CheckFloat64HoleParameters>>::destroy_check_float64_hole_parameters,
        delete: |p0| unsafe {
            <Operator1<CheckFloat64HoleParameters>>::destroy_check_float64_hole_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckFloat64HoleParameters>>());
        },
        equals: <Operator1<CheckFloat64HoleParameters>>::equals_check_float64_hole_parameters,
        hash_code: <Operator1<CheckFloat64HoleParameters>>::hash_code_check_float64_hole_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<CheckFloat64HoleParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<CheckFloat64HoleParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_CHECK_FOR_MINUS_ZERO_MODE_VTABLE: rt::Const<
    (rt::VTable<Operator1Vtable<CheckForMinusZeroMode>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<CheckForMinusZeroMode, OpEqualTo<CheckForMinusZeroMode>, OpHash<CheckForMinusZeroMode>> {
        destroy: <Operator1<CheckForMinusZeroMode>>::destroy_check_for_minus_zero_mode,
        delete: |p0| unsafe {
            <Operator1<CheckForMinusZeroMode>>::destroy_check_for_minus_zero_mode(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckForMinusZeroMode>>());
        },
        equals: <Operator1<CheckForMinusZeroMode>>::equals_check_for_minus_zero_mode,
        hash_code: <Operator1<CheckForMinusZeroMode>>::hash_code_check_for_minus_zero_mode,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<CheckForMinusZeroMode>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<CheckForMinusZeroMode>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_CHECK_HOMOMORPHIC_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CheckHomomorphicParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        CheckHomomorphicParameters,
        OpEqualTo<CheckHomomorphicParameters>,
        OpHash<CheckHomomorphicParameters>,
    > {
        destroy: <Operator1<CheckHomomorphicParameters>>::destroy_check_homomorphic_parameters,
        delete: |p0| unsafe {
            <Operator1<CheckHomomorphicParameters>>::destroy_check_homomorphic_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckHomomorphicParameters>>());
        },
        equals: <Operator1<CheckHomomorphicParameters>>::equals_check_homomorphic_parameters,
        hash_code: <Operator1<CheckHomomorphicParameters>>::hash_code_check_homomorphic_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<CheckHomomorphicParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<CheckHomomorphicParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_CHECK_IF_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CheckIfParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<CheckIfParameters, OpEqualTo<CheckIfParameters>, OpHash<CheckIfParameters>> {
            destroy: <Operator1<CheckIfParameters>>::destroy_check_if_parameters,
            delete: |p0| unsafe {
                <Operator1<CheckIfParameters>>::destroy_check_if_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckIfParameters>>());
            },
            equals: <Operator1<CheckIfParameters>>::equals_check_if_parameters,
            hash_code: <Operator1<CheckIfParameters>>::hash_code_check_if_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<CheckIfParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<CheckIfParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_CHECK_MAPS_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CheckMapsParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<CheckMapsParameters, OpEqualTo<CheckMapsParameters>, OpHash<CheckMapsParameters>> {
            destroy: <Operator1<CheckMapsParameters>>::destroy_check_maps_parameters,
            delete: |p0| unsafe {
                <Operator1<CheckMapsParameters>>::destroy_check_maps_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckMapsParameters>>());
            },
            equals: <Operator1<CheckMapsParameters>>::equals_check_maps_parameters,
            hash_code: <Operator1<CheckMapsParameters>>::hash_code_check_maps_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<CheckMapsParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<CheckMapsParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_CHECK_MINUS_ZERO_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CheckMinusZeroParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        CheckMinusZeroParameters,
        OpEqualTo<CheckMinusZeroParameters>,
        OpHash<CheckMinusZeroParameters>,
    > {
        destroy: <Operator1<CheckMinusZeroParameters>>::destroy_check_minus_zero_parameters,
        delete: |p0| unsafe {
            <Operator1<CheckMinusZeroParameters>>::destroy_check_minus_zero_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckMinusZeroParameters>>());
        },
        equals: <Operator1<CheckMinusZeroParameters>>::equals_check_minus_zero_parameters,
        hash_code: <Operator1<CheckMinusZeroParameters>>::hash_code_check_minus_zero_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<CheckMinusZeroParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<CheckMinusZeroParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_CHECK_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CheckParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<CheckParameters, OpEqualTo<CheckParameters>, OpHash<CheckParameters>> {
            destroy: <Operator1<CheckParameters>>::destroy_check_parameters,
            delete: |p0| unsafe {
                <Operator1<CheckParameters>>::destroy_check_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckParameters>>());
            },
            equals: <Operator1<CheckParameters>>::equals_check_parameters,
            hash_code: <Operator1<CheckParameters>>::hash_code_check_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<CheckParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<CheckParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_CHECK_TAGGED_INPUT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CheckTaggedInputParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        CheckTaggedInputParameters,
        OpEqualTo<CheckTaggedInputParameters>,
        OpHash<CheckTaggedInputParameters>,
    > {
        destroy: <Operator1<CheckTaggedInputParameters>>::destroy_check_tagged_input_parameters,
        delete: |p0| unsafe {
            <Operator1<CheckTaggedInputParameters>>::destroy_check_tagged_input_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CheckTaggedInputParameters>>());
        },
        equals: <Operator1<CheckTaggedInputParameters>>::equals_check_tagged_input_parameters,
        hash_code: <Operator1<CheckTaggedInputParameters>>::hash_code_check_tagged_input_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<CheckTaggedInputParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<CheckTaggedInputParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_CLONE_OBJECT_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CloneObjectParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<
            CloneObjectParameters,
            OpEqualTo<CloneObjectParameters>,
            OpHash<CloneObjectParameters>,
        > {
            destroy: <Operator1<CloneObjectParameters>>::destroy_clone_object_parameters,
            delete: |p0| unsafe {
                <Operator1<CloneObjectParameters>>::destroy_clone_object_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CloneObjectParameters>>());
            },
            equals: <Operator1<CloneObjectParameters>>::equals_clone_object_parameters,
            hash_code: <Operator1<CloneObjectParameters>>::hash_code_clone_object_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<CloneObjectParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<CloneObjectParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_CONSTRUCT_FORWARD_VARARGS_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<ConstructForwardVarargsParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        ConstructForwardVarargsParameters,
        OpEqualTo<ConstructForwardVarargsParameters>,
        OpHash<ConstructForwardVarargsParameters>,
    > {
        destroy: <Operator1<ConstructForwardVarargsParameters>>::destroy_construct_forward_varargs_parameters,
        delete: |p0| unsafe {
            <Operator1<ConstructForwardVarargsParameters>>::destroy_construct_forward_varargs_parameters(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<Operator1<ConstructForwardVarargsParameters>>(),
            );
        },
        equals: <Operator1<ConstructForwardVarargsParameters>>::equals_construct_forward_varargs_parameters,
        hash_code: <Operator1<ConstructForwardVarargsParameters>>::hash_code_construct_forward_varargs_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<ConstructForwardVarargsParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<ConstructForwardVarargsParameters>>::print_parameter_ostream(
                p0,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_CONSTRUCT_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ConstructParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<ConstructParameters, OpEqualTo<ConstructParameters>, OpHash<ConstructParameters>> {
            destroy: <Operator1<ConstructParameters>>::destroy_construct_parameters,
            delete: |p0| unsafe {
                <Operator1<ConstructParameters>>::destroy_construct_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ConstructParameters>>());
            },
            equals: <Operator1<ConstructParameters>>::equals_construct_parameters,
            hash_code: <Operator1<ConstructParameters>>::hash_code_construct_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ConstructParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ConstructParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_CONTEXT_ACCESS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ContextAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<ContextAccess, OpEqualTo<ContextAccess>, OpHash<ContextAccess>> {
            destroy: <Operator1<ContextAccess>>::destroy_context_access,
            delete: |p0| unsafe {
                <Operator1<ContextAccess>>::destroy_context_access(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ContextAccess>>());
            },
            equals: <Operator1<ContextAccess>>::equals_context_access,
            hash_code: <Operator1<ContextAccess>>::hash_code_context_access,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ContextAccess>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ContextAccess>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_CREATE_ARRAY_ITERATOR_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CreateArrayIteratorParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        CreateArrayIteratorParameters,
        OpEqualTo<CreateArrayIteratorParameters>,
        OpHash<CreateArrayIteratorParameters>,
    > {
        destroy: <Operator1<CreateArrayIteratorParameters>>::destroy_create_array_iterator_parameters,
        delete: |p0| unsafe {
            <Operator1<CreateArrayIteratorParameters>>::destroy_create_array_iterator_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CreateArrayIteratorParameters>>());
        },
        equals: <Operator1<CreateArrayIteratorParameters>>::equals_create_array_iterator_parameters,
        hash_code: <Operator1<CreateArrayIteratorParameters>>::hash_code_create_array_iterator_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<CreateArrayIteratorParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<CreateArrayIteratorParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_CREATE_ARRAY_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CreateArrayParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<
            CreateArrayParameters,
            OpEqualTo<CreateArrayParameters>,
            OpHash<CreateArrayParameters>,
        > {
            destroy: <Operator1<CreateArrayParameters>>::destroy_create_array_parameters,
            delete: |p0| unsafe {
                <Operator1<CreateArrayParameters>>::destroy_create_array_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CreateArrayParameters>>());
            },
            equals: <Operator1<CreateArrayParameters>>::equals_create_array_parameters,
            hash_code: <Operator1<CreateArrayParameters>>::hash_code_create_array_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<CreateArrayParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<CreateArrayParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_CREATE_BOUND_FUNCTION_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CreateBoundFunctionParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        CreateBoundFunctionParameters,
        OpEqualTo<CreateBoundFunctionParameters>,
        OpHash<CreateBoundFunctionParameters>,
    > {
        destroy: <Operator1<CreateBoundFunctionParameters>>::destroy_create_bound_function_parameters,
        delete: |p0| unsafe {
            <Operator1<CreateBoundFunctionParameters>>::destroy_create_bound_function_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CreateBoundFunctionParameters>>());
        },
        equals: <Operator1<CreateBoundFunctionParameters>>::equals_create_bound_function_parameters,
        hash_code: <Operator1<CreateBoundFunctionParameters>>::hash_code_create_bound_function_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<CreateBoundFunctionParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<CreateBoundFunctionParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_CREATE_COLLECTION_ITERATOR_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CreateCollectionIteratorParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        CreateCollectionIteratorParameters,
        OpEqualTo<CreateCollectionIteratorParameters>,
        OpHash<CreateCollectionIteratorParameters>,
    > {
        destroy: <Operator1<CreateCollectionIteratorParameters>>::destroy_create_collection_iterator_parameters,
        delete: |p0| unsafe {
            <Operator1<CreateCollectionIteratorParameters>>::destroy_create_collection_iterator_parameters(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<Operator1<CreateCollectionIteratorParameters>>(),
            );
        },
        equals: <Operator1<CreateCollectionIteratorParameters>>::equals_create_collection_iterator_parameters,
        hash_code: <Operator1<CreateCollectionIteratorParameters>>::hash_code_create_collection_iterator_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<CreateCollectionIteratorParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<CreateCollectionIteratorParameters>>::print_parameter_ostream(
                p0,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_CREATE_FUNCTION_CONTEXT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CreateFunctionContextParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        CreateFunctionContextParameters,
        OpEqualTo<CreateFunctionContextParameters>,
        OpHash<CreateFunctionContextParameters>,
    > {
        destroy: <Operator1<CreateFunctionContextParameters>>::destroy_create_function_context_parameters,
        delete: |p0| unsafe {
            <Operator1<CreateFunctionContextParameters>>::destroy_create_function_context_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CreateFunctionContextParameters>>());
        },
        equals: <Operator1<CreateFunctionContextParameters>>::equals_create_function_context_parameters,
        hash_code: <Operator1<CreateFunctionContextParameters>>::hash_code_create_function_context_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<CreateFunctionContextParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<CreateFunctionContextParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_CREATE_GENERATOR_OBJECT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CreateGeneratorObjectParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        CreateGeneratorObjectParameters,
        OpEqualTo<CreateGeneratorObjectParameters>,
        OpHash<CreateGeneratorObjectParameters>,
    > {
        destroy: <Operator1<CreateGeneratorObjectParameters>>::destroy_create_generator_object_parameters,
        delete: |p0| unsafe {
            <Operator1<CreateGeneratorObjectParameters>>::destroy_create_generator_object_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CreateGeneratorObjectParameters>>());
        },
        equals: <Operator1<CreateGeneratorObjectParameters>>::equals_create_generator_object_parameters,
        hash_code: <Operator1<CreateGeneratorObjectParameters>>::hash_code_create_generator_object_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<CreateGeneratorObjectParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<CreateGeneratorObjectParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_CREATE_LITERAL_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CreateLiteralParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        CreateLiteralParameters,
        OpEqualTo<CreateLiteralParameters>,
        OpHash<CreateLiteralParameters>,
    > {
        destroy: <Operator1<CreateLiteralParameters>>::destroy_create_literal_parameters,
        delete: |p0| unsafe {
            <Operator1<CreateLiteralParameters>>::destroy_create_literal_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<CreateLiteralParameters>>());
        },
        equals: <Operator1<CreateLiteralParameters>>::equals_create_literal_parameters,
        hash_code: <Operator1<CreateLiteralParameters>>::hash_code_create_literal_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<CreateLiteralParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<CreateLiteralParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_DEFINE_NAMED_OWN_PROPERTY_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<DefineNamedOwnPropertyParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        DefineNamedOwnPropertyParameters,
        OpEqualTo<DefineNamedOwnPropertyParameters>,
        OpHash<DefineNamedOwnPropertyParameters>,
    > {
        destroy: <Operator1<DefineNamedOwnPropertyParameters>>::destroy_define_named_own_property_parameters,
        delete: |p0| unsafe {
            <Operator1<DefineNamedOwnPropertyParameters>>::destroy_define_named_own_property_parameters(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<Operator1<DefineNamedOwnPropertyParameters>>(),
            );
        },
        equals: <Operator1<DefineNamedOwnPropertyParameters>>::equals_define_named_own_property_parameters,
        hash_code: <Operator1<DefineNamedOwnPropertyParameters>>::hash_code_define_named_own_property_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DefineNamedOwnPropertyParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DefineNamedOwnPropertyParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_DEOPTIMIZE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<DeoptimizeParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<DeoptimizeParameters, OpEqualTo<DeoptimizeParameters>, OpHash<DeoptimizeParameters>> {
            destroy: <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters,
            delete: |p0| unsafe {
                <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<DeoptimizeParameters>>());
            },
            equals: <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters,
            hash_code: <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<DeoptimizeParameters>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<DeoptimizeParameters>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_ELEMENT_ACCESS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ElementAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<ElementAccess, OpEqualTo<ElementAccess>, OpHash<ElementAccess>> {
            destroy: <Operator1<ElementAccess>>::destroy_element_access,
            delete: |p0| unsafe {
                <Operator1<ElementAccess>>::destroy_element_access(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ElementAccess>>());
            },
            equals: <Operator1<ElementAccess>>::equals_element_access,
            hash_code: <Operator1<ElementAccess>>::hash_code_element_access,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ElementAccess>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ElementAccess>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_ELEMENTS_TRANSITION_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ElementsTransition>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<ElementsTransition, OpEqualTo<ElementsTransition>, OpHash<ElementsTransition>> {
            destroy: <Operator1<ElementsTransition>>::destroy_elements_transition,
            delete: |p0| unsafe {
                <Operator1<ElementsTransition>>::destroy_elements_transition(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ElementsTransition>>());
            },
            equals: <Operator1<ElementsTransition>>::equals_elements_transition,
            hash_code: <Operator1<ElementsTransition>>::hash_code_elements_transition,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ElementsTransition>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ElementsTransition>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_ELEMENTS_TRANSITION_WITH_MULTIPLE_SOURCES_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<ElementsTransitionWithMultipleSources>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        ElementsTransitionWithMultipleSources,
        OpEqualTo<ElementsTransitionWithMultipleSources>,
        OpHash<ElementsTransitionWithMultipleSources>,
    > {
        destroy: <Operator1<ElementsTransitionWithMultipleSources>>::destroy_elements_transition_with_multiple_sources,
        delete: |p0| unsafe {
            <Operator1<ElementsTransitionWithMultipleSources>>::destroy_elements_transition_with_multiple_sources(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<Operator1<ElementsTransitionWithMultipleSources>>(),
            );
        },
        equals: <Operator1<ElementsTransitionWithMultipleSources>>::equals_elements_transition_with_multiple_sources,
        hash_code:
            <Operator1<ElementsTransitionWithMultipleSources>>::hash_code_elements_transition_with_multiple_sources,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<ElementsTransitionWithMultipleSources>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<ElementsTransitionWithMultipleSources>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_EMBEDDED_HINT_PARAMETER_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<EmbeddedHintParameter>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<
            EmbeddedHintParameter,
            OpEqualTo<EmbeddedHintParameter>,
            OpHash<EmbeddedHintParameter>,
        > {
            destroy: <Operator1<EmbeddedHintParameter>>::destroy_embedded_hint_parameter,
            delete: |p0| unsafe {
                <Operator1<EmbeddedHintParameter>>::destroy_embedded_hint_parameter(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<EmbeddedHintParameter>>());
            },
            equals: <Operator1<EmbeddedHintParameter>>::equals_embedded_hint_parameter,
            hash_code: <Operator1<EmbeddedHintParameter>>::hash_code_embedded_hint_parameter,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<EmbeddedHintParameter>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<EmbeddedHintParameter>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_EXIT_MACHINE_GRAPH_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<ExitMachineGraphParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        ExitMachineGraphParameters,
        OpEqualTo<ExitMachineGraphParameters>,
        OpHash<ExitMachineGraphParameters>,
    > {
        destroy: <Operator1<ExitMachineGraphParameters>>::destroy_exit_machine_graph_parameters,
        delete: |p0| unsafe {
            <Operator1<ExitMachineGraphParameters>>::destroy_exit_machine_graph_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ExitMachineGraphParameters>>());
        },
        equals: <Operator1<ExitMachineGraphParameters>>::equals_exit_machine_graph_parameters,
        hash_code: <Operator1<ExitMachineGraphParameters>>::hash_code_exit_machine_graph_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<ExitMachineGraphParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<ExitMachineGraphParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_FAST_API_CALL_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<FastApiCallParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<
            FastApiCallParameters,
            OpEqualTo<FastApiCallParameters>,
            OpHash<FastApiCallParameters>,
        > {
            destroy: <Operator1<FastApiCallParameters>>::destroy_fast_api_call_parameters,
            delete: |p0| unsafe {
                <Operator1<FastApiCallParameters>>::destroy_fast_api_call_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<FastApiCallParameters>>());
            },
            equals: <Operator1<FastApiCallParameters>>::equals_fast_api_call_parameters,
            hash_code: <Operator1<FastApiCallParameters>>::hash_code_fast_api_call_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<FastApiCallParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<FastApiCallParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_FEEDBACK_PARAMETER_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<FeedbackParameter>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<FeedbackParameter, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>> {
            destroy: <Operator1<FeedbackParameter>>::destroy_feedback_parameter,
            delete: |p0| unsafe {
                <Operator1<FeedbackParameter>>::destroy_feedback_parameter(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<FeedbackParameter>>());
            },
            equals: <Operator1<FeedbackParameter>>::equals_feedback_parameter,
            hash_code: <Operator1<FeedbackParameter>>::hash_code_feedback_parameter,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<FeedbackParameter>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<FeedbackParameter>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_FEEDBACK_SOURCE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<FeedbackSource>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<FeedbackSource, OpEqualTo<FeedbackSource>, OpHash<FeedbackSource>> {
            destroy: <Operator1<FeedbackSource>>::destroy_feedback_source,
            delete: |p0| unsafe {
                <Operator1<FeedbackSource>>::destroy_feedback_source(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<FeedbackSource>>());
            },
            equals: <Operator1<FeedbackSource>>::equals_feedback_source,
            hash_code: <Operator1<FeedbackSource>>::hash_code_feedback_source,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<FeedbackSource>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<FeedbackSource>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_FIELD_ACCESS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<FieldAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<FieldAccess, OpEqualTo<FieldAccess>, OpHash<FieldAccess>> {
            destroy: <Operator1<FieldAccess>>::destroy_field_access,
            delete: |p0| unsafe {
                <Operator1<FieldAccess>>::destroy_field_access(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<FieldAccess>>());
            },
            equals: <Operator1<FieldAccess>>::equals_field_access,
            hash_code: <Operator1<FieldAccess>>::hash_code_field_access,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<FieldAccess>>::print_to_impl_field_access(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<FieldAccess>>::print_parameter_2(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_FOR_IN_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ForInParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<ForInParameters, OpEqualTo<ForInParameters>, OpHash<ForInParameters>> {
            destroy: <Operator1<ForInParameters>>::destroy_for_in_parameters,
            delete: |p0| unsafe {
                <Operator1<ForInParameters>>::destroy_for_in_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ForInParameters>>());
            },
            equals: <Operator1<ForInParameters>>::equals_for_in_parameters,
            hash_code: <Operator1<ForInParameters>>::hash_code_for_in_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ForInParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ForInParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_FOR_OF_NEXT_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ForOfNextParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<ForOfNextParameters, OpEqualTo<ForOfNextParameters>, OpHash<ForOfNextParameters>> {
            destroy: <Operator1<ForOfNextParameters>>::destroy_for_of_next_parameters,
            delete: |p0| unsafe {
                <Operator1<ForOfNextParameters>>::destroy_for_of_next_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ForOfNextParameters>>());
            },
            equals: <Operator1<ForOfNextParameters>>::equals_for_of_next_parameters,
            hash_code: <Operator1<ForOfNextParameters>>::hash_code_for_of_next_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ForOfNextParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ForOfNextParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_FRAME_STATE_INFO_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<FrameStateInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<FrameStateInfo, OpEqualTo<FrameStateInfo>, OpHash<FrameStateInfo>> {
            destroy: <Operator1<FrameStateInfo>>::destroy_frame_state_info,
            delete: |p0| unsafe {
                <Operator1<FrameStateInfo>>::destroy_frame_state_info(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<FrameStateInfo>>());
            },
            equals: <Operator1<FrameStateInfo>>::equals_frame_state_info,
            hash_code: <Operator1<FrameStateInfo>>::hash_code_frame_state_info,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<FrameStateInfo>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<FrameStateInfo>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_GET_ITERATOR_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<GetIteratorParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<
            GetIteratorParameters,
            OpEqualTo<GetIteratorParameters>,
            OpHash<GetIteratorParameters>,
        > {
            destroy: <Operator1<GetIteratorParameters>>::destroy_get_iterator_parameters,
            delete: |p0| unsafe {
                <Operator1<GetIteratorParameters>>::destroy_get_iterator_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<GetIteratorParameters>>());
            },
            equals: <Operator1<GetIteratorParameters>>::equals_get_iterator_parameters,
            hash_code: <Operator1<GetIteratorParameters>>::hash_code_get_iterator_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<GetIteratorParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<GetIteratorParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_GET_TEMPLATE_OBJECT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<GetTemplateObjectParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        GetTemplateObjectParameters,
        OpEqualTo<GetTemplateObjectParameters>,
        OpHash<GetTemplateObjectParameters>,
    > {
        destroy: <Operator1<GetTemplateObjectParameters>>::destroy_get_template_object_parameters,
        delete: |p0| unsafe {
            <Operator1<GetTemplateObjectParameters>>::destroy_get_template_object_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<GetTemplateObjectParameters>>());
        },
        equals: <Operator1<GetTemplateObjectParameters>>::equals_get_template_object_parameters,
        hash_code: <Operator1<GetTemplateObjectParameters>>::hash_code_get_template_object_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<GetTemplateObjectParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<GetTemplateObjectParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_GROW_FAST_ELEMENTS_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<GrowFastElementsParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        GrowFastElementsParameters,
        OpEqualTo<GrowFastElementsParameters>,
        OpHash<GrowFastElementsParameters>,
    > {
        destroy: <Operator1<GrowFastElementsParameters>>::destroy_grow_fast_elements_parameters,
        delete: |p0| unsafe {
            <Operator1<GrowFastElementsParameters>>::destroy_grow_fast_elements_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<GrowFastElementsParameters>>());
        },
        equals: <Operator1<GrowFastElementsParameters>>::equals_grow_fast_elements_parameters,
        hash_code: <Operator1<GrowFastElementsParameters>>::hash_code_grow_fast_elements_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<GrowFastElementsParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<GrowFastElementsParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_IF_VALUE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<IfValueParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<IfValueParameters, OpEqualTo<IfValueParameters>, OpHash<IfValueParameters>> {
            destroy: <Operator1<IfValueParameters>>::destroy_if_value_parameters,
            delete: |p0| unsafe {
                <Operator1<IfValueParameters>>::destroy_if_value_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<IfValueParameters>>());
            },
            equals: <Operator1<IfValueParameters>>::equals_if_value_parameters,
            hash_code: <Operator1<IfValueParameters>>::hash_code_if_value_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<IfValueParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<IfValueParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_JS_WASM_CALL_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<JSWasmCallParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<JSWasmCallParameters, OpEqualTo<JSWasmCallParameters>, OpHash<JSWasmCallParameters>> {
            destroy: <Operator1<JSWasmCallParameters>>::destroy_js_wasm_call_parameters,
            delete: |p0| unsafe {
                <Operator1<JSWasmCallParameters>>::destroy_js_wasm_call_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<JSWasmCallParameters>>());
            },
            equals: <Operator1<JSWasmCallParameters>>::equals_js_wasm_call_parameters,
            hash_code: <Operator1<JSWasmCallParameters>>::hash_code_js_wasm_call_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<JSWasmCallParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<JSWasmCallParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_LOAD_DICTIONARY_FIELD_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<LoadDictionaryFieldParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        LoadDictionaryFieldParameters,
        OpEqualTo<LoadDictionaryFieldParameters>,
        OpHash<LoadDictionaryFieldParameters>,
    > {
        destroy: <Operator1<LoadDictionaryFieldParameters>>::destroy_load_dictionary_field_parameters,
        delete: |p0| unsafe {
            <Operator1<LoadDictionaryFieldParameters>>::destroy_load_dictionary_field_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<LoadDictionaryFieldParameters>>());
        },
        equals: <Operator1<LoadDictionaryFieldParameters>>::equals_load_dictionary_field_parameters,
        hash_code: <Operator1<LoadDictionaryFieldParameters>>::hash_code_load_dictionary_field_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<LoadDictionaryFieldParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<LoadDictionaryFieldParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_LOAD_GLOBAL_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<LoadGlobalParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<LoadGlobalParameters, OpEqualTo<LoadGlobalParameters>, OpHash<LoadGlobalParameters>> {
            destroy: <Operator1<LoadGlobalParameters>>::destroy_load_global_parameters,
            delete: |p0| unsafe {
                <Operator1<LoadGlobalParameters>>::destroy_load_global_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<LoadGlobalParameters>>());
            },
            equals: <Operator1<LoadGlobalParameters>>::equals_load_global_parameters,
            hash_code: <Operator1<LoadGlobalParameters>>::hash_code_load_global_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<LoadGlobalParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<LoadGlobalParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_LOAD_LANE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<LoadLaneParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<LoadLaneParameters, OpEqualTo<LoadLaneParameters>, OpHash<LoadLaneParameters>> {
            destroy: <Operator1<LoadLaneParameters>>::destroy_load_lane_parameters,
            delete: |p0| unsafe {
                <Operator1<LoadLaneParameters>>::destroy_load_lane_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<LoadLaneParameters>>());
            },
            equals: <Operator1<LoadLaneParameters>>::equals_load_lane_parameters,
            hash_code: <Operator1<LoadLaneParameters>>::hash_code_load_lane_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<LoadLaneParameters>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<LoadLaneParameters>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_LOAD_TRANSFORM_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<LoadTransformParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        LoadTransformParameters,
        OpEqualTo<LoadTransformParameters>,
        OpHash<LoadTransformParameters>,
    > {
        destroy: <Operator1<LoadTransformParameters>>::destroy_load_transform_parameters,
        delete: |p0| unsafe {
            <Operator1<LoadTransformParameters>>::destroy_load_transform_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<LoadTransformParameters>>());
        },
        equals: <Operator1<LoadTransformParameters>>::equals_load_transform_parameters,
        hash_code: <Operator1<LoadTransformParameters>>::hash_code_load_transform_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<LoadTransformParameters>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<LoadTransformParameters>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_LOAD_TRUSTED_POINTER_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<LoadTrustedPointerParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        LoadTrustedPointerParameters,
        OpEqualTo<LoadTrustedPointerParameters>,
        OpHash<LoadTrustedPointerParameters>,
    > {
        destroy: <Operator1<LoadTrustedPointerParameters>>::destroy_load_trusted_pointer_parameters,
        delete: |p0| unsafe {
            <Operator1<LoadTrustedPointerParameters>>::destroy_load_trusted_pointer_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<LoadTrustedPointerParameters>>());
        },
        equals: <Operator1<LoadTrustedPointerParameters>>::equals_load_trusted_pointer_parameters,
        hash_code: <Operator1<LoadTrustedPointerParameters>>::hash_code_load_trusted_pointer_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<LoadTrustedPointerParameters>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<LoadTrustedPointerParameters>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_NAMED_ACCESS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<NamedAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<NamedAccess, OpEqualTo<NamedAccess>, OpHash<NamedAccess>> {
            destroy: <Operator1<NamedAccess>>::destroy_named_access,
            delete: |p0| unsafe {
                <Operator1<NamedAccess>>::destroy_named_access(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<NamedAccess>>());
            },
            equals: <Operator1<NamedAccess>>::equals_named_access,
            hash_code: <Operator1<NamedAccess>>::hash_code_named_access,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<NamedAccess>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<NamedAccess>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_NEW_ARGUMENTS_ELEMENTS_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<NewArgumentsElementsParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        NewArgumentsElementsParameters,
        OpEqualTo<NewArgumentsElementsParameters>,
        OpHash<NewArgumentsElementsParameters>,
    > {
        destroy: <Operator1<NewArgumentsElementsParameters>>::destroy_new_arguments_elements_parameters,
        delete: |p0| unsafe {
            <Operator1<NewArgumentsElementsParameters>>::destroy_new_arguments_elements_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<NewArgumentsElementsParameters>>());
        },
        equals: <Operator1<NewArgumentsElementsParameters>>::equals_new_arguments_elements_parameters,
        hash_code: <Operator1<NewArgumentsElementsParameters>>::hash_code_new_arguments_elements_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<NewArgumentsElementsParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<NewArgumentsElementsParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_NUMBER_OPERATION_HINT_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<NumberOperationHint>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<NumberOperationHint, OpEqualTo<NumberOperationHint>, OpHash<NumberOperationHint>> {
            destroy: <Operator1<NumberOperationHint>>::destroy_number_operation_hint,
            delete: |p0| unsafe {
                <Operator1<NumberOperationHint>>::destroy_number_operation_hint(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<NumberOperationHint>>());
            },
            equals: <Operator1<NumberOperationHint>>::equals_number_operation_hint,
            hash_code: <Operator1<NumberOperationHint>>::hash_code_number_operation_hint,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<NumberOperationHint>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<NumberOperationHint>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_NUMBER_OPERATION_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<NumberOperationParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        NumberOperationParameters,
        OpEqualTo<NumberOperationParameters>,
        OpHash<NumberOperationParameters>,
    > {
        destroy: <Operator1<NumberOperationParameters>>::destroy_number_operation_parameters,
        delete: |p0| unsafe {
            <Operator1<NumberOperationParameters>>::destroy_number_operation_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<NumberOperationParameters>>());
        },
        equals: <Operator1<NumberOperationParameters>>::equals_number_operation_parameters,
        hash_code: <Operator1<NumberOperationParameters>>::hash_code_number_operation_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<NumberOperationParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<NumberOperationParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_OBJECT_ACCESS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ObjectAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<ObjectAccess, OpEqualTo<ObjectAccess>, OpHash<ObjectAccess>> {
            destroy: <Operator1<ObjectAccess>>::destroy_object_access,
            delete: |p0| unsafe {
                <Operator1<ObjectAccess>>::destroy_object_access(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ObjectAccess>>());
            },
            equals: <Operator1<ObjectAccess>>::equals_object_access,
            hash_code: <Operator1<ObjectAccess>>::hash_code_object_access,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ObjectAccess>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ObjectAccess>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_OBJECT_STATE_INFO_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ObjectStateInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<ObjectStateInfo, OpEqualTo<ObjectStateInfo>, OpHash<ObjectStateInfo>> {
            destroy: <Operator1<ObjectStateInfo>>::destroy_object_state_info,
            delete: |p0| unsafe {
                <Operator1<ObjectStateInfo>>::destroy_object_state_info(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ObjectStateInfo>>());
            },
            equals: <Operator1<ObjectStateInfo>>::equals_object_state_info,
            hash_code: <Operator1<ObjectStateInfo>>::hash_code_object_state_info,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ObjectStateInfo>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ObjectStateInfo>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_PARAMETER_INFO_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ParameterInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<ParameterInfo, OpEqualTo<ParameterInfo>, OpHash<ParameterInfo>> {
            destroy: <Operator1<ParameterInfo>>::destroy_parameter_info,
            delete: |p0| unsafe {
                <Operator1<ParameterInfo>>::destroy_parameter_info(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ParameterInfo>>());
            },
            equals: <Operator1<ParameterInfo>>::equals_parameter_info,
            hash_code: <Operator1<ParameterInfo>>::hash_code_parameter_info,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_PROPERTY_ACCESS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<PropertyAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<PropertyAccess, OpEqualTo<PropertyAccess>, OpHash<PropertyAccess>> {
            destroy: <Operator1<PropertyAccess>>::destroy_property_access,
            delete: |p0| unsafe {
                <Operator1<PropertyAccess>>::destroy_property_access(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<PropertyAccess>>());
            },
            equals: <Operator1<PropertyAccess>>::equals_property_access,
            hash_code: <Operator1<PropertyAccess>>::hash_code_property_access,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<PropertyAccess>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<PropertyAccess>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_REGION_OBSERVABILITY_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<RegionObservability>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<RegionObservability, OpEqualTo<RegionObservability>, OpHash<RegionObservability>> {
            destroy: <Operator1<RegionObservability>>::destroy_region_observability,
            delete: |p0| unsafe {
                <Operator1<RegionObservability>>::destroy_region_observability(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<RegionObservability>>());
            },
            equals: <Operator1<RegionObservability>>::equals_region_observability,
            hash_code: <Operator1<RegionObservability>>::hash_code_region_observability,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<RegionObservability>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<RegionObservability>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_RELOCATABLE_PTR_CONSTANT_INFO_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<RelocatablePtrConstantInfo>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        RelocatablePtrConstantInfo,
        OpEqualTo<RelocatablePtrConstantInfo>,
        OpHash<RelocatablePtrConstantInfo>,
    > {
        destroy: <Operator1<RelocatablePtrConstantInfo>>::destroy_relocatable_ptr_constant_info,
        delete: |p0| unsafe {
            <Operator1<RelocatablePtrConstantInfo>>::destroy_relocatable_ptr_constant_info(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<RelocatablePtrConstantInfo>>());
        },
        equals: <Operator1<RelocatablePtrConstantInfo>>::equals_relocatable_ptr_constant_info,
        hash_code: <Operator1<RelocatablePtrConstantInfo>>::hash_code_relocatable_ptr_constant_info,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<RelocatablePtrConstantInfo>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<RelocatablePtrConstantInfo>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_SL_VERIFIER_HINT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<SLVerifierHintParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        SLVerifierHintParameters,
        OpEqualTo<SLVerifierHintParameters>,
        OpHash<SLVerifierHintParameters>,
    > {
        destroy: <Operator1<SLVerifierHintParameters>>::destroy_sl_verifier_hint_parameters,
        delete: |p0| unsafe {
            <Operator1<SLVerifierHintParameters>>::destroy_sl_verifier_hint_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<SLVerifierHintParameters>>());
        },
        equals: <Operator1<SLVerifierHintParameters>>::equals_sl_verifier_hint_parameters,
        hash_code: <Operator1<SLVerifierHintParameters>>::hash_code_sl_verifier_hint_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<SLVerifierHintParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<SLVerifierHintParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_SCOPE_INFO_REF_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ScopeInfoRef>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<ScopeInfoRef, OpEqualTo<ScopeInfoRef>, OpHash<ScopeInfoRef>> {
            destroy: <Operator1<ScopeInfoRef>>::destroy_scope_info_ref,
            delete: |p0| unsafe {
                <Operator1<ScopeInfoRef>>::destroy_scope_info_ref(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ScopeInfoRef>>());
            },
            equals: <Operator1<ScopeInfoRef>>::equals_scope_info_ref,
            hash_code: <Operator1<ScopeInfoRef>>::hash_code_scope_info_ref,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ScopeInfoRef>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ScopeInfoRef>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_SELECT_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<SelectParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<SelectParameters, OpEqualTo<SelectParameters>, OpHash<SelectParameters>> {
            destroy: <Operator1<SelectParameters>>::destroy_select_parameters,
            delete: |p0| unsafe {
                <Operator1<SelectParameters>>::destroy_select_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<SelectParameters>>());
            },
            equals: <Operator1<SelectParameters>>::equals_select_parameters,
            hash_code: <Operator1<SelectParameters>>::hash_code_select_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SelectParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SelectParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_SET_PROTOTYPE_PROPERTIES_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<SetPrototypePropertiesParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        SetPrototypePropertiesParameters,
        OpEqualTo<SetPrototypePropertiesParameters>,
        OpHash<SetPrototypePropertiesParameters>,
    > {
        destroy: <Operator1<SetPrototypePropertiesParameters>>::destroy_set_prototype_properties_parameters,
        delete: |p0| unsafe {
            <Operator1<SetPrototypePropertiesParameters>>::destroy_set_prototype_properties_parameters(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<Operator1<SetPrototypePropertiesParameters>>(),
            );
        },
        equals: <Operator1<SetPrototypePropertiesParameters>>::equals_set_prototype_properties_parameters,
        hash_code: <Operator1<SetPrototypePropertiesParameters>>::hash_code_set_prototype_properties_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<SetPrototypePropertiesParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<SetPrototypePropertiesParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_SHARED_FUNCTION_INFO_REF_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<SharedFunctionInfoRef>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<
            SharedFunctionInfoRef,
            OpEqualTo<SharedFunctionInfoRef>,
            OpHash<SharedFunctionInfoRef>,
        > {
            destroy: <Operator1<SharedFunctionInfoRef>>::destroy_shared_function_info_ref,
            delete: |p0| unsafe {
                <Operator1<SharedFunctionInfoRef>>::destroy_shared_function_info_ref(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<SharedFunctionInfoRef>>());
            },
            equals: <Operator1<SharedFunctionInfoRef>>::equals_shared_function_info_ref,
            hash_code: <Operator1<SharedFunctionInfoRef>>::hash_code_shared_function_info_ref,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SharedFunctionInfoRef>>::print_to_impl_shared_function_info_ref(
                    p0,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SharedFunctionInfoRef>>::print_parameter_shared_function_info_ref(
                    p0,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_SHIFT_KIND_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ShiftKind>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<ShiftKind, OpEqualTo<ShiftKind>, OpHash<ShiftKind>> {
            destroy: <Operator1<ShiftKind>>::destroy_shift_kind,
            delete: |p0| unsafe {
                <Operator1<ShiftKind>>::destroy_shift_kind(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ShiftKind>>());
            },
            equals: <Operator1<ShiftKind>>::equals_shift_kind,
            hash_code: <Operator1<ShiftKind>>::hash_code_shift_kind,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ShiftKind>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ShiftKind>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_S128_IMMEDIATE_PARAMETER_VTABLE: rt::Const<
    (rt::VTable<Operator1Vtable<S128ImmediateParameter>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<S128ImmediateParameter, OpEqualTo<S128ImmediateParameter>, OpHash<S128ImmediateParameter>> {
        destroy: <Operator1<S128ImmediateParameter>>::destroy_s128_immediate_parameter,
        delete: |p0| unsafe {
            <Operator1<S128ImmediateParameter>>::destroy_s128_immediate_parameter(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<S128ImmediateParameter>>());
        },
        equals: <Operator1<S128ImmediateParameter>>::equals_s128_immediate_parameter,
        hash_code: <Operator1<S128ImmediateParameter>>::hash_code_s128_immediate_parameter,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<S128ImmediateParameter>>::print_to_impl_s128_immediate_parameter(
                p0,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<S128ImmediateParameter>>::print_parameter_s128_immediate_parameter(
                p0,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_SPARSE_INPUT_MASK_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<SparseInputMask>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<SparseInputMask, OpEqualTo<SparseInputMask>, OpHash<SparseInputMask>> {
            destroy: <Operator1<SparseInputMask>>::destroy_sparse_input_mask,
            delete: |p0| unsafe {
                <Operator1<SparseInputMask>>::destroy_sparse_input_mask(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<SparseInputMask>>());
            },
            equals: <Operator1<SparseInputMask>>::equals_sparse_input_mask,
            hash_code: <Operator1<SparseInputMask>>::hash_code_sparse_input_mask,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_SPECULATIVE_BIGINT_AS_N_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<SpeculativeBigIntAsNParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        SpeculativeBigIntAsNParameters,
        OpEqualTo<SpeculativeBigIntAsNParameters>,
        OpHash<SpeculativeBigIntAsNParameters>,
    > {
        destroy: <Operator1<SpeculativeBigIntAsNParameters>>::destroy_speculative_bigint_as_n_parameters,
        delete: |p0| unsafe {
            <Operator1<SpeculativeBigIntAsNParameters>>::destroy_speculative_bigint_as_n_parameters(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<SpeculativeBigIntAsNParameters>>());
        },
        equals: <Operator1<SpeculativeBigIntAsNParameters>>::equals_speculative_bigint_as_n_parameters,
        hash_code: <Operator1<SpeculativeBigIntAsNParameters>>::hash_code_speculative_bigint_as_n_parameters,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<SpeculativeBigIntAsNParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<SpeculativeBigIntAsNParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_STACK_CHECK_KIND_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<StackCheckKind>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<StackCheckKind, OpEqualTo<StackCheckKind>, OpHash<StackCheckKind>> {
            destroy: <Operator1<StackCheckKind>>::destroy_stack_check_kind,
            delete: |p0| unsafe {
                <Operator1<StackCheckKind>>::destroy_stack_check_kind(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<StackCheckKind>>());
            },
            equals: <Operator1<StackCheckKind>>::equals_stack_check_kind,
            hash_code: <Operator1<StackCheckKind>>::hash_code_stack_check_kind,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<StackCheckKind>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<StackCheckKind>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_STACK_SLOT_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<StackSlotRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        StackSlotRepresentation,
        OpEqualTo<StackSlotRepresentation>,
        OpHash<StackSlotRepresentation>,
    > {
        destroy: <Operator1<StackSlotRepresentation>>::destroy_stack_slot_representation,
        delete: |p0| unsafe {
            <Operator1<StackSlotRepresentation>>::destroy_stack_slot_representation(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<StackSlotRepresentation>>());
        },
        equals: <Operator1<StackSlotRepresentation>>::equals_stack_slot_representation,
        hash_code: <Operator1<StackSlotRepresentation>>::hash_code_stack_slot_representation,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<StackSlotRepresentation>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<StackSlotRepresentation>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_STORE_GLOBAL_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<StoreGlobalParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<
            StoreGlobalParameters,
            OpEqualTo<StoreGlobalParameters>,
            OpHash<StoreGlobalParameters>,
        > {
            destroy: <Operator1<StoreGlobalParameters>>::destroy_store_global_parameters,
            delete: |p0| unsafe {
                <Operator1<StoreGlobalParameters>>::destroy_store_global_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<StoreGlobalParameters>>());
            },
            equals: <Operator1<StoreGlobalParameters>>::equals_store_global_parameters,
            hash_code: <Operator1<StoreGlobalParameters>>::hash_code_store_global_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<StoreGlobalParameters>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<StoreGlobalParameters>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_STORE_LANE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<StoreLaneParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<StoreLaneParameters, OpEqualTo<StoreLaneParameters>, OpHash<StoreLaneParameters>> {
            destroy: <Operator1<StoreLaneParameters>>::destroy_store_lane_parameters,
            delete: |p0| unsafe {
                <Operator1<StoreLaneParameters>>::destroy_store_lane_parameters(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<StoreLaneParameters>>());
            },
            equals: <Operator1<StoreLaneParameters>>::equals_store_lane_parameters,
            hash_code: <Operator1<StoreLaneParameters>>::hash_code_store_lane_parameters,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<StoreLaneParameters>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<StoreLaneParameters>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_STORE_PAIR_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<StorePairRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<
        StorePairRepresentation,
        OpEqualTo<StorePairRepresentation>,
        OpHash<StorePairRepresentation>,
    > {
        destroy: <Operator1<StorePairRepresentation>>::destroy_store_pair_representation,
        delete: |p0| unsafe {
            <Operator1<StorePairRepresentation>>::destroy_store_pair_representation(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<StorePairRepresentation>>());
        },
        equals: <Operator1<StorePairRepresentation>>::equals_store_pair_representation,
        hash_code: <Operator1<StorePairRepresentation>>::hash_code_store_pair_representation,
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<StorePairRepresentation>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<StorePairRepresentation>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_STORE_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<StoreRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<StoreRepresentation, OpEqualTo<StoreRepresentation>, OpHash<StoreRepresentation>> {
            destroy: <Operator1<StoreRepresentation>>::destroy_store_representation,
            delete: |p0| unsafe {
                <Operator1<StoreRepresentation>>::destroy_store_representation(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<StoreRepresentation>>());
            },
            equals: <Operator1<StoreRepresentation>>::equals_store_representation,
            hash_code: <Operator1<StoreRepresentation>>::hash_code_store_representation,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<StoreRepresentation>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<StoreRepresentation>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_TO_OBJECT_MODE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ToObjectMode>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<ToObjectMode, OpEqualTo<ToObjectMode>, OpHash<ToObjectMode>> {
            destroy: <Operator1<ToObjectMode>>::destroy_to_object_mode,
            delete: |p0| unsafe {
                <Operator1<ToObjectMode>>::destroy_to_object_mode(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ToObjectMode>>());
            },
            equals: <Operator1<ToObjectMode>>::equals_to_object_mode,
            hash_code: <Operator1<ToObjectMode>>::hash_code_to_object_mode,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ToObjectMode>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ToObjectMode>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_TRAP_ID_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<i32, OpEqualTo<i32>, OpHash<i32>> {
        destroy: <Operator1<i32>>::destroy_trap_id,
        delete: |p0| unsafe {
            <Operator1<i32>>::destroy_trap_id(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<i32>>());
        },
        equals: <Operator1<i32>>::equals_trap_id,
        hash_code: <Operator1<i32>>::hash_code_trap_id,
        print_to_impl: |p0, p1, p2| unsafe { <Operator1<i32>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_TRUNCATE_KIND_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<TruncateKind>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<TruncateKind, OpEqualTo<TruncateKind>, OpHash<TruncateKind>> {
            destroy: <Operator1<TruncateKind>>::destroy_truncate_kind,
            delete: |p0| unsafe {
                <Operator1<TruncateKind>>::destroy_truncate_kind(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<TruncateKind>>());
            },
            equals: <Operator1<TruncateKind>>::equals_truncate_kind,
            hash_code: <Operator1<TruncateKind>>::hash_code_truncate_kind,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<TruncateKind>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<TruncateKind>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_TYPE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<Type>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Operator1Vtable::<Type, OpEqualTo<Type>, OpHash<Type>> {
        destroy: <Operator1<Type>>::destroy_type,
        delete: |p0| unsafe {
            <Operator1<Type>>::destroy_type(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<Type>>());
        },
        equals: <Operator1<Type>>::equals_type,
        hash_code: <Operator1<Type>>::hash_code_type,
        print_to_impl: |p0, p1, p2| unsafe { <Operator1<Type>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<Type>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static OPERATOR1_TYPED_OBJECT_STATE_INFO_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<TypedObjectStateInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<TypedObjectStateInfo, OpEqualTo<TypedObjectStateInfo>, OpHash<TypedObjectStateInfo>> {
            destroy: <Operator1<TypedObjectStateInfo>>::destroy_typed_object_state_info,
            delete: |p0| unsafe {
                <Operator1<TypedObjectStateInfo>>::destroy_typed_object_state_info(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<TypedObjectStateInfo>>());
            },
            equals: <Operator1<TypedObjectStateInfo>>::equals_typed_object_state_info,
            hash_code: <Operator1<TypedObjectStateInfo>>::hash_code_typed_object_state_info,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<TypedObjectStateInfo>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<TypedObjectStateInfo>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_TYPED_STATE_VALUE_INFO_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<TypedStateValueInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<TypedStateValueInfo, OpEqualTo<TypedStateValueInfo>, OpHash<TypedStateValueInfo>> {
            destroy: <Operator1<TypedStateValueInfo>>::destroy_typed_state_value_info,
            delete: |p0| unsafe {
                <Operator1<TypedStateValueInfo>>::destroy_typed_state_value_info(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<TypedStateValueInfo>>());
            },
            equals: <Operator1<TypedStateValueInfo>>::equals_typed_state_value_info,
            hash_code: <Operator1<TypedStateValueInfo>>::hash_code_typed_state_value_info,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<TypedStateValueInfo>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<TypedStateValueInfo>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_USE_INFO_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<UseInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<UseInfo, OpEqualTo<UseInfo>, OpHash<UseInfo>> {
            destroy: <Operator1<UseInfo>>::destroy_use_info,
            delete: |p0| unsafe {
                <Operator1<UseInfo>>::destroy_use_info(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<UseInfo>>());
            },
            equals: <Operator1<UseInfo>>::equals_use_info,
            hash_code: <Operator1<UseInfo>>::hash_code_use_info,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<UseInfo>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<UseInfo>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_WASM_ELEMENT_INFO_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<WasmElementInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<WasmElementInfo, OpEqualTo<WasmElementInfo>, OpHash<WasmElementInfo>> {
            destroy: <Operator1<WasmElementInfo>>::destroy_wasm_element_info,
            delete: |p0| unsafe {
                <Operator1<WasmElementInfo>>::destroy_wasm_element_info(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<WasmElementInfo>>());
            },
            equals: <Operator1<WasmElementInfo>>::equals_wasm_element_info,
            hash_code: <Operator1<WasmElementInfo>>::hash_code_wasm_element_info,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<WasmElementInfo>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<WasmElementInfo>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_WASM_FIELD_INFO_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<WasmFieldInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<WasmFieldInfo, OpEqualTo<WasmFieldInfo>, OpHash<WasmFieldInfo>> {
            destroy: <Operator1<WasmFieldInfo>>::destroy_wasm_field_info,
            delete: |p0| unsafe {
                <Operator1<WasmFieldInfo>>::destroy_wasm_field_info(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<WasmFieldInfo>>());
            },
            equals: <Operator1<WasmFieldInfo>>::equals_wasm_field_info,
            hash_code: <Operator1<WasmFieldInfo>>::hash_code_wasm_field_info,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<WasmFieldInfo>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<WasmFieldInfo>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_WASM_TYPE_CHECK_CONFIG_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<WasmTypeCheckConfig>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>> {
            destroy: <Operator1<WasmTypeCheckConfig>>::destroy_wasm_type_check_config,
            delete: |p0| unsafe {
                <Operator1<WasmTypeCheckConfig>>::destroy_wasm_type_check_config(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<WasmTypeCheckConfig>>());
            },
            equals: <Operator1<WasmTypeCheckConfig>>::equals_wasm_type_check_config,
            hash_code: <Operator1<WasmTypeCheckConfig>>::hash_code_wasm_type_check_config,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<WasmTypeCheckConfig>>::print_to_impl_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<WasmTypeCheckConfig>>::print_parameter_ostream(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static OPERATOR1_VALUE_TYPE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ValueType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Operator1Vtable::<ValueType, OpEqualTo<ValueType>, OpHash<ValueType>> {
            destroy: <Operator1<ValueType>>::destroy_value_type,
            delete: |p0| unsafe {
                <Operator1<ValueType>>::destroy_value_type(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<Operator1<ValueType>>());
            },
            equals: <Operator1<ValueType>>::equals_value_type,
            hash_code: <Operator1<ValueType>>::hash_code_value_type,
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ValueType>>::print_to_impl(p0, p1, PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ValueType>>::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
            },
            _of: std::marker::PhantomData,
        },
    },));

#[inline(always)]
pub unsafe fn check_range_u8(val: usize) -> u8 {
    // The getters on Operator for input and output counts currently return int.
    // Thus check that the given value fits in the integer range.
    // TODO(titzer): Remove this check once the getters return size_t.
    let _cmp = cmp_le_impl_usize(val, (u8::MAX as usize).min(MAX_INT as usize));
    rt::check!(
        _cmp,
        v8_fatal,
        c"val <= std::min(static_cast<size_t>(std::numeric_limits<N>::max()), static_cast<size_t>(kMaxInt))"
    );
    val as u8
}

#[inline(always)]
pub unsafe fn check_range_u32(val: usize) -> u32 {
    // The getters on Operator for input and output counts currently return int.
    // Thus check that the given value fits in the integer range.
    // TODO(titzer): Remove this check once the getters return size_t.
    let _cmp = cmp_le_impl_usize(val, (u32::MAX as usize).min(MAX_INT as usize));
    rt::check!(
        _cmp,
        v8_fatal,
        c"val <= std::min(static_cast<size_t>(std::numeric_limits<N>::max()), static_cast<size_t>(kMaxInt))"
    );
    val as u32
}
