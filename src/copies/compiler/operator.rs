// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/operator.cc, src/compiler/operator.h

use std::marker::PhantomData;
use std::ptr;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::CharTraitsI8;
use crate::src::base::flags::Flags;
use crate::src::base::hashing::{BitEqualToF32, BitEqualToF64, BitHashF32, BitHashF64, hash, hash_combine_with_2_args_2};
use crate::src::base::logging::v8_fatal;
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
use crate::src::handles::handles::Handle_2;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::Float64;
use crate::src::wasm::struct_types::ArrayType;
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone::ZoneObject;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use rt::{Place as _, Ptr, Text as _};

impl Operator1<bool> {
    #[inline]
    pub unsafe fn construct_bool(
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
        parameter: bool,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_BOOL_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<Ptr<i8>> {
    #[inline]
    pub unsafe fn construct_str(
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
        parameter: Ptr<i8>,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_STR_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<Ptr<CallDescriptor>> {
    #[inline]
    pub unsafe fn construct_call_descriptor(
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
        parameter: Ptr<CallDescriptor>,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CALL_DESCRIPTOR_VTABLE));
        self.m().parameter = parameter;
    }

    #[inline(always)]
    pub unsafe fn dyn_print_parameter(&self, os: Ptr<ostream>, verbose: PrintVerbosity) {
        ((*self.p().cast::<Ptr<Operator1Vtable<Ptr<CallDescriptor>>>>()).print_parameter)(
            self.p().raw(),
            os.raw(),
            verbose as i32,
        )
    }

    #[inline]
    pub unsafe fn print_to_impl_call_descriptor(&self, os: Ptr<ostream>, verbose: PrintVerbosity) {
        print_str(os, self.mnemonic());
        self.dyn_print_parameter(os, verbose);
    }
}

impl Operator1<Ptr<ArrayType>> {
    #[inline]
    pub unsafe fn construct_array_type(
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
        parameter: Ptr<ArrayType>,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_ARRAY_TYPE_VTABLE));
        self.m().parameter = parameter;
    }

    #[inline]
    pub unsafe fn print_to_impl_array_type(&self, os: Ptr<ostream>, verbose: PrintVerbosity) {
        print_str(os, self.mnemonic());
        self.print_parameter_ostream_4(os, verbose);
    }
}

impl Operator1<f64, OpEqualToF64, OpHashF64> {
    #[inline]
    pub unsafe fn construct_f64(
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
        parameter: f64,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_F64_VTABLE));
        self.m().parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals(&self, other: Ptr<Operator>) -> bool {
        if self.opcode() != other.opcode() {
            return false;
        }
        BitEqualToF64 { _empty: 0 }.call(*self.parameter(), *Self::cast(other).parameter())
    }

    #[inline]
    pub unsafe fn hash_code(&self) -> usize {
        hash_combine_with_2_args_2(self.opcode(), BitHashF64 { _empty: 0 }.call(*self.parameter()))
    }
}

impl Operator1<f32, OpEqualToF32, OpHashF32> {
    #[inline]
    pub unsafe fn construct_f32(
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
        parameter: f32,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_F32_VTABLE));
        self.m().parameter = parameter;
    }

    #[inline]
    pub unsafe fn equals(&self, other: Ptr<Operator>) -> bool {
        if self.opcode() != other.opcode() {
            return false;
        }
        BitEqualToF32 { _empty: 0 }.call(*self.parameter(), *Self::cast(other).parameter())
    }

    #[inline]
    pub unsafe fn hash_code(&self) -> usize {
        hash_combine_with_2_args_2(self.opcode(), BitHashF32 { _empty: 0 }.call(*self.parameter()))
    }
}

impl Operator1<i32> {
    #[inline]
    pub unsafe fn construct_i32(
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
        parameter: i32,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_I32_VTABLE));
        self.m().parameter = parameter;
    }

    #[inline]
    pub unsafe fn construct_trap_id(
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
        parameter: TrapId,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_TRAP_ID_VTABLE));
        self.m().parameter = parameter;
    }

    #[inline]
    pub unsafe fn hash_code_i32(&self) -> usize {
        hash_combine_with_2_args_2(
            self.opcode(),
            hash::<i32> { _empty: 0, _of: PhantomData }.call_i32(*self.parameter()),
        )
    }
}

impl Operator1<isize> {
    #[inline]
    pub unsafe fn construct_isize(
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
        parameter: isize,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_ISIZE_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<u32> {
    #[inline]
    pub unsafe fn construct_u32(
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
        parameter: u32,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_U32_VTABLE));
        self.m().parameter = parameter;
    }

    #[inline]
    pub unsafe fn construct_external_array_type(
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
        parameter: ExternalArrayType,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_EXTERNAL_ARRAY_TYPE_VTABLE));
        self.m().parameter = parameter;
    }

    // For most parameter types, we have only a verbose way to print them, namely
    // ostream << parameter. But for some types it is particularly useful to have
    // a shorter way to print them for the node labels in Turbolizer. The
    // following method can be overridden to provide a concise and a verbose
    // printing of a parameter.

    #[inline]
    pub unsafe fn print_parameter_external_array_type(&self, os: Ptr<ostream>, verbose: PrintVerbosity) {
        print_str(print_str(os, c"[".p()).shl_i32(*self.parameter() as i32), c"]".p());
    }

    #[inline]
    pub unsafe fn print_to_impl_external_array_type(&self, os: Ptr<ostream>, verbose: PrintVerbosity) {
        print_str(os, self.mnemonic());
        self.print_parameter_external_array_type(os, verbose);
    }
}

impl Operator1<usize> {
    #[inline]
    pub unsafe fn construct_usize(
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
        parameter: usize,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_USIZE_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<AtomicMemoryOrder> {
    #[inline]
    pub unsafe fn construct_atomic_memory_order(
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
        parameter: AtomicMemoryOrder,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_ATOMIC_MEMORY_ORDER_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<BranchHint> {
    #[inline]
    pub unsafe fn construct_branch_hint(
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
        parameter: BranchHint,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_BRANCH_HINT_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ConvertReceiverMode> {
    #[inline]
    pub unsafe fn construct_convert_receiver_mode(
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
        parameter: ConvertReceiverMode,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CONVERT_RECEIVER_MODE_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CreateArgumentsType> {
    #[inline]
    pub unsafe fn construct_create_arguments_type(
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
        parameter: CreateArgumentsType,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CREATE_ARGUMENTS_TYPE_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ElementsKind> {
    #[inline]
    pub unsafe fn construct_elements_kind(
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
        parameter: ElementsKind,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_ELEMENTS_KIND_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ExternalReference> {
    #[inline]
    pub unsafe fn construct_external_reference(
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
        parameter: ExternalReference,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_EXTERNAL_REFERENCE_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<Float64> {
    #[inline]
    pub unsafe fn construct_float64(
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
        parameter: Float64,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_FLOAT64_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1FeedbackCell {
    #[inline]
    pub unsafe fn construct_feedback_cell(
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
        parameter: Handle_2<FeedbackCell>,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_FEEDBACK_CELL_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1HeapObject {
    #[inline]
    pub unsafe fn construct_heap_object(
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
        parameter: Handle_2<HeapObject>,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_HEAP_OBJECT_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<MachineRepresentation> {
    #[inline]
    pub unsafe fn construct_machine_representation(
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
        parameter: MachineRepresentation,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_MACHINE_REPRESENTATION_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<MachineType> {
    #[inline]
    pub unsafe fn construct_machine_type(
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
        parameter: MachineType,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_MACHINE_TYPE_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<SilenceNanMode> {
    #[inline]
    pub unsafe fn construct_silence_nan_mode(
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
        parameter: SilenceNanMode,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_SILENCE_NAN_MODE_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ZoneCompactSet<MapRef>> {
    #[inline]
    pub unsafe fn construct_map_ref(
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
        parameter: ZoneCompactSet<MapRef>,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_MAP_REF_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<TransitionAndStoreElementParameters> {
    #[inline]
    pub unsafe fn construct_transition_and_store_element_parameters(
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
        parameter: TransitionAndStoreElementParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_TRANSITION_AND_STORE_ELEMENT_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<TransitionAndStoreNonNumberElementParameters> {
    #[inline]
    pub unsafe fn construct_transition_and_store_non_number_element_parameters(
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
        parameter: TransitionAndStoreNonNumberElementParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_TRANSITION_AND_STORE_NON_NUMBER_ELEMENT_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<TransitionAndStoreNumberElementParameters> {
    #[inline]
    pub unsafe fn construct_transition_and_store_number_element_parameters(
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
        parameter: TransitionAndStoreNumberElementParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_TRANSITION_AND_STORE_NUMBER_ELEMENT_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<AllocateParameters> {
    #[inline]
    pub unsafe fn construct_allocate_parameters(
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
        parameter: AllocateParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_ALLOCATE_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<AssertNotNullParameters> {
    #[inline]
    pub unsafe fn construct_assert_not_null_parameters(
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
        parameter: AssertNotNullParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_ASSERT_NOT_NULL_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<AssertParameters> {
    #[inline]
    pub unsafe fn construct_assert_parameters(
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
        parameter: AssertParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_ASSERT_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<AtomicLoadParameters> {
    #[inline]
    pub unsafe fn construct_atomic_load_parameters(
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
        parameter: AtomicLoadParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_ATOMIC_LOAD_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<AtomicOpParameters> {
    #[inline]
    pub unsafe fn construct_atomic_op_parameters(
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
        parameter: AtomicOpParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_ATOMIC_OP_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<AtomicStoreParameters> {
    #[inline]
    pub unsafe fn construct_atomic_store_parameters(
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
        parameter: AtomicStoreParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_ATOMIC_STORE_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<BigIntOperationHint> {
    #[inline]
    pub unsafe fn construct_bigint_operation_hint(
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
        parameter: BigIntOperationHint,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_BIGINT_OPERATION_HINT_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<BigIntOperationParameters> {
    #[inline]
    pub unsafe fn construct_bigint_operation_parameters(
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
        parameter: BigIntOperationParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_BIGINT_OPERATION_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<BranchParameters> {
    #[inline]
    pub unsafe fn construct_branch_parameters(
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
        parameter: BranchParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_BRANCH_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CallForwardVarargsParameters> {
    #[inline]
    pub unsafe fn construct_call_forward_varargs_parameters(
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
        parameter: CallForwardVarargsParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CALL_FORWARD_VARARGS_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CallParameters> {
    #[inline]
    pub unsafe fn construct_call_parameters(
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
        parameter: CallParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CALL_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CallRuntimeParameters> {
    #[inline]
    pub unsafe fn construct_call_runtime_parameters(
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
        parameter: CallRuntimeParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CALL_RUNTIME_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CheckBoundsParameters> {
    #[inline]
    pub unsafe fn construct_check_bounds_parameters(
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
        parameter: CheckBoundsParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CHECK_BOUNDS_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CheckFloat64HoleParameters> {
    #[inline]
    pub unsafe fn construct_check_float64_hole_parameters(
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
        parameter: CheckFloat64HoleParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CHECK_FLOAT64_HOLE_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CheckForMinusZeroMode> {
    #[inline]
    pub unsafe fn construct_check_for_minus_zero_mode(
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
        parameter: CheckForMinusZeroMode,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CHECK_FOR_MINUS_ZERO_MODE_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CheckHomomorphicParameters> {
    #[inline]
    pub unsafe fn construct_check_homomorphic_parameters(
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
        parameter: CheckHomomorphicParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CHECK_HOMOMORPHIC_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CheckIfParameters> {
    #[inline]
    pub unsafe fn construct_check_if_parameters(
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
        parameter: CheckIfParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CHECK_IF_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CheckMapsParameters> {
    #[inline]
    pub unsafe fn construct_check_maps_parameters(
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
        parameter: CheckMapsParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CHECK_MAPS_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CheckMinusZeroParameters> {
    #[inline]
    pub unsafe fn construct_check_minus_zero_parameters(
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
        parameter: CheckMinusZeroParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CHECK_MINUS_ZERO_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CheckParameters> {
    #[inline]
    pub unsafe fn construct_check_parameters(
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
        parameter: CheckParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CHECK_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CheckTaggedInputParameters> {
    #[inline]
    pub unsafe fn construct_check_tagged_input_parameters(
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
        parameter: CheckTaggedInputParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CHECK_TAGGED_INPUT_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CloneObjectParameters> {
    #[inline]
    pub unsafe fn construct_clone_object_parameters(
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
        parameter: CloneObjectParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CLONE_OBJECT_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ConstructForwardVarargsParameters> {
    #[inline]
    pub unsafe fn construct_construct_forward_varargs_parameters(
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
        parameter: ConstructForwardVarargsParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CONSTRUCT_FORWARD_VARARGS_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ConstructParameters> {
    #[inline]
    pub unsafe fn construct_construct_parameters(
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
        parameter: ConstructParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CONSTRUCT_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ContextAccess> {
    #[inline]
    pub unsafe fn construct_context_access(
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
        parameter: ContextAccess,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CONTEXT_ACCESS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CreateArrayIteratorParameters> {
    #[inline]
    pub unsafe fn construct_create_array_iterator_parameters(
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
        parameter: CreateArrayIteratorParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CREATE_ARRAY_ITERATOR_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CreateArrayParameters> {
    #[inline]
    pub unsafe fn construct_create_array_parameters(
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
        parameter: CreateArrayParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CREATE_ARRAY_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CreateBoundFunctionParameters> {
    #[inline]
    pub unsafe fn construct_create_bound_function_parameters(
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
        parameter: CreateBoundFunctionParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CREATE_BOUND_FUNCTION_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CreateCollectionIteratorParameters> {
    #[inline]
    pub unsafe fn construct_create_collection_iterator_parameters(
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
        parameter: CreateCollectionIteratorParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CREATE_COLLECTION_ITERATOR_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CreateFunctionContextParameters> {
    #[inline]
    pub unsafe fn construct_create_function_context_parameters(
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
        parameter: CreateFunctionContextParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CREATE_FUNCTION_CONTEXT_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CreateGeneratorObjectParameters> {
    #[inline]
    pub unsafe fn construct_create_generator_object_parameters(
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
        parameter: CreateGeneratorObjectParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CREATE_GENERATOR_OBJECT_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<CreateLiteralParameters> {
    #[inline]
    pub unsafe fn construct_create_literal_parameters(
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
        parameter: CreateLiteralParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_CREATE_LITERAL_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<DefineNamedOwnPropertyParameters> {
    #[inline]
    pub unsafe fn construct_define_named_own_property_parameters(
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
        parameter: DefineNamedOwnPropertyParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_DEFINE_NAMED_OWN_PROPERTY_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<DeoptimizeParameters> {
    #[inline]
    pub unsafe fn construct_deoptimize_parameters(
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
        parameter: DeoptimizeParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_DEOPTIMIZE_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ElementAccess> {
    #[inline]
    pub unsafe fn construct_element_access(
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
        parameter: ElementAccess,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_ELEMENT_ACCESS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ElementsTransition> {
    #[inline]
    pub unsafe fn construct_elements_transition(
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
        parameter: ElementsTransition,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_ELEMENTS_TRANSITION_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ElementsTransitionWithMultipleSources> {
    #[inline]
    pub unsafe fn construct_elements_transition_with_multiple_sources(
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
        parameter: ElementsTransitionWithMultipleSources,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_ELEMENTS_TRANSITION_WITH_MULTIPLE_SOURCES_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<EmbeddedHintParameter> {
    #[inline]
    pub unsafe fn construct_embedded_hint_parameter(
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
        parameter: EmbeddedHintParameter,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_EMBEDDED_HINT_PARAMETER_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ExitMachineGraphParameters> {
    #[inline]
    pub unsafe fn construct_exit_machine_graph_parameters(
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
        parameter: ExitMachineGraphParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_EXIT_MACHINE_GRAPH_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<FastApiCallParameters> {
    #[inline]
    pub unsafe fn construct_fast_api_call_parameters(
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
        parameter: FastApiCallParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_FAST_API_CALL_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<FeedbackParameter> {
    #[inline]
    pub unsafe fn construct_feedback_parameter(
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
        parameter: FeedbackParameter,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_FEEDBACK_PARAMETER_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<FeedbackSource> {
    #[inline]
    pub unsafe fn construct_feedback_source(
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
        parameter: FeedbackSource,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_FEEDBACK_SOURCE_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<FieldAccess> {
    #[inline]
    pub unsafe fn construct_field_access(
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
        parameter: FieldAccess,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_FIELD_ACCESS_VTABLE));
        self.m().parameter = parameter;
    }

    #[inline]
    pub unsafe fn print_to_impl_field_access(&self, os: Ptr<ostream>, verbose: PrintVerbosity) {
        print_str(os, self.mnemonic());
        self.print_parameter_2(os, verbose);
    }
}

impl Operator1<ForInParameters> {
    #[inline]
    pub unsafe fn construct_for_in_parameters(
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
        parameter: ForInParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_FOR_IN_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ForOfNextParameters> {
    #[inline]
    pub unsafe fn construct_for_of_next_parameters(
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
        parameter: ForOfNextParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_FOR_OF_NEXT_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<FrameStateInfo> {
    #[inline]
    pub unsafe fn construct_frame_state_info(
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
        parameter: FrameStateInfo,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_FRAME_STATE_INFO_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<GetIteratorParameters> {
    #[inline]
    pub unsafe fn construct_get_iterator_parameters(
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
        parameter: GetIteratorParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_GET_ITERATOR_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<GetTemplateObjectParameters> {
    #[inline]
    pub unsafe fn construct_get_template_object_parameters(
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
        parameter: GetTemplateObjectParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_GET_TEMPLATE_OBJECT_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<GrowFastElementsParameters> {
    #[inline]
    pub unsafe fn construct_grow_fast_elements_parameters(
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
        parameter: GrowFastElementsParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_GROW_FAST_ELEMENTS_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<IfValueParameters> {
    #[inline]
    pub unsafe fn construct_if_value_parameters(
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
        parameter: IfValueParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_IF_VALUE_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<JSWasmCallParameters> {
    #[inline]
    pub unsafe fn construct_js_wasm_call_parameters(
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
        parameter: JSWasmCallParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_JS_WASM_CALL_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<LoadDictionaryFieldParameters> {
    #[inline]
    pub unsafe fn construct_load_dictionary_field_parameters(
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
        parameter: LoadDictionaryFieldParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_LOAD_DICTIONARY_FIELD_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<LoadGlobalParameters> {
    #[inline]
    pub unsafe fn construct_load_global_parameters(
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
        parameter: LoadGlobalParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_LOAD_GLOBAL_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<LoadLaneParameters> {
    #[inline]
    pub unsafe fn construct_load_lane_parameters(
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
        parameter: LoadLaneParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_LOAD_LANE_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<LoadTransformParameters> {
    #[inline]
    pub unsafe fn construct_load_transform_parameters(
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
        parameter: LoadTransformParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_LOAD_TRANSFORM_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<LoadTrustedPointerParameters> {
    #[inline]
    pub unsafe fn construct_load_trusted_pointer_parameters(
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
        parameter: LoadTrustedPointerParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_LOAD_TRUSTED_POINTER_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<NamedAccess> {
    #[inline]
    pub unsafe fn construct_named_access(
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
        parameter: NamedAccess,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_NAMED_ACCESS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<NewArgumentsElementsParameters> {
    #[inline]
    pub unsafe fn construct_new_arguments_elements_parameters(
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
        parameter: NewArgumentsElementsParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_NEW_ARGUMENTS_ELEMENTS_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<NumberOperationHint> {
    #[inline]
    pub unsafe fn construct_number_operation_hint(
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
        parameter: NumberOperationHint,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_NUMBER_OPERATION_HINT_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<NumberOperationParameters> {
    #[inline]
    pub unsafe fn construct_number_operation_parameters(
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
        parameter: NumberOperationParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_NUMBER_OPERATION_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ObjectAccess> {
    #[inline]
    pub unsafe fn construct_object_access(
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
        parameter: ObjectAccess,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_OBJECT_ACCESS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ObjectStateInfo> {
    #[inline]
    pub unsafe fn construct_object_state_info(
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
        parameter: ObjectStateInfo,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_OBJECT_STATE_INFO_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ParameterInfo> {
    #[inline]
    pub unsafe fn construct_parameter_info(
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
        parameter: ParameterInfo,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_PARAMETER_INFO_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<PropertyAccess> {
    #[inline]
    pub unsafe fn construct_property_access(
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
        parameter: PropertyAccess,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_PROPERTY_ACCESS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<RegionObservability> {
    #[inline]
    pub unsafe fn construct_region_observability(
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
        parameter: RegionObservability,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_REGION_OBSERVABILITY_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<RelocatablePtrConstantInfo> {
    #[inline]
    pub unsafe fn construct_relocatable_ptr_constant_info(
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
        parameter: RelocatablePtrConstantInfo,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_RELOCATABLE_PTR_CONSTANT_INFO_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<SLVerifierHintParameters> {
    #[inline]
    pub unsafe fn construct_sl_verifier_hint_parameters(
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
        parameter: SLVerifierHintParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_SL_VERIFIER_HINT_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ScopeInfoRef> {
    #[inline]
    pub unsafe fn construct_scope_info_ref(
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
        parameter: ScopeInfoRef,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_SCOPE_INFO_REF_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<SelectParameters> {
    #[inline]
    pub unsafe fn construct_select_parameters(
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
        parameter: SelectParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_SELECT_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<SetPrototypePropertiesParameters> {
    #[inline]
    pub unsafe fn construct_set_prototype_properties_parameters(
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
        parameter: SetPrototypePropertiesParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_SET_PROTOTYPE_PROPERTIES_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<SharedFunctionInfoRef> {
    #[inline]
    pub unsafe fn construct_shared_function_info_ref(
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
        parameter: SharedFunctionInfoRef,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_SHARED_FUNCTION_INFO_REF_VTABLE));
        self.m().parameter = parameter;
    }

    #[inline]
    pub unsafe fn hash_code_shared_function_info_ref(&self) -> usize {
        hash_combine_with_2_args_2(
            self.opcode(),
            hash::<SharedFunctionInfoRef> { _empty: 0, _of: PhantomData }.call_2(self.parameter()),
        )
    }

    #[inline]
    pub unsafe fn print_parameter_shared_function_info_ref(&self, os: Ptr<ostream>, verbose: PrintVerbosity) {
        print_str(print_object_ref(print_str(os, c"[".p()), self.parameter().base.base), c"]".p());
    }

    #[inline]
    pub unsafe fn print_to_impl_shared_function_info_ref(&self, os: Ptr<ostream>, verbose: PrintVerbosity) {
        print_str(os, self.mnemonic());
        self.print_parameter_shared_function_info_ref(os, verbose);
    }
}

impl Operator1<ShiftKind> {
    #[inline]
    pub unsafe fn construct_shift_kind(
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
        parameter: ShiftKind,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_SHIFT_KIND_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<S128ImmediateParameter> {
    #[inline]
    pub unsafe fn construct_s128_immediate_parameter(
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
        parameter: S128ImmediateParameter,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_S128_IMMEDIATE_PARAMETER_VTABLE));
        self.m().parameter = parameter;
    }

    #[inline]
    pub unsafe fn hash_code_s128_immediate_parameter(&self) -> usize {
        hash_combine_with_2_args_2(
            self.opcode(),
            hash::<S128ImmediateParameter> { _empty: 0, _of: PhantomData }
                .call_s128_immediate_parameter(self.parameter()),
        )
    }

    #[inline]
    pub unsafe fn print_parameter_s128_immediate_parameter(&self, os: Ptr<ostream>, verbose: PrintVerbosity) {
        print_str(print_s128_immediate_parameter(print_str(os, c"[".p()), self.parameter()), c"]".p());
    }

    #[inline]
    pub unsafe fn print_to_impl_s128_immediate_parameter(&self, os: Ptr<ostream>, verbose: PrintVerbosity) {
        print_str(os, self.mnemonic());
        self.print_parameter_s128_immediate_parameter(os, verbose);
    }
}

impl Operator1<SparseInputMask> {
    #[inline]
    pub unsafe fn construct_sparse_input_mask(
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
        parameter: SparseInputMask,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_SPARSE_INPUT_MASK_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<SpeculativeBigIntAsNParameters> {
    #[inline]
    pub unsafe fn construct_speculative_bigint_as_n_parameters(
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
        parameter: SpeculativeBigIntAsNParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_SPECULATIVE_BIGINT_AS_N_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<StackCheckKind> {
    #[inline]
    pub unsafe fn construct_stack_check_kind(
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
        parameter: StackCheckKind,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_STACK_CHECK_KIND_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<StackSlotRepresentation> {
    #[inline]
    pub unsafe fn construct_stack_slot_representation(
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
        parameter: StackSlotRepresentation,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_STACK_SLOT_REPRESENTATION_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<StoreGlobalParameters> {
    #[inline]
    pub unsafe fn construct_store_global_parameters(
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
        parameter: StoreGlobalParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_STORE_GLOBAL_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<StoreLaneParameters> {
    #[inline]
    pub unsafe fn construct_store_lane_parameters(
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
        parameter: StoreLaneParameters,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_STORE_LANE_PARAMETERS_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<StorePairRepresentation> {
    #[inline]
    pub unsafe fn construct_store_pair_representation(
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
        parameter: StorePairRepresentation,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_STORE_PAIR_REPRESENTATION_VTABLE));
        self.m().parameter = parameter;
    }

    #[inline]
    pub unsafe fn hash_code_store_pair_representation(&self) -> usize {
        hash_combine_with_2_args_2(
            self.opcode(),
            hash::<StorePairRepresentation> { _empty: 0, _of: PhantomData }
                .call_store_pair_representation(self.parameter()),
        )
    }
}

impl Operator1<StoreRepresentation> {
    #[inline]
    pub unsafe fn construct_store_representation(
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
        parameter: StoreRepresentation,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_STORE_REPRESENTATION_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ToObjectMode> {
    #[inline]
    pub unsafe fn construct_to_object_mode(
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
        parameter: ToObjectMode,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_TO_OBJECT_MODE_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<TruncateKind> {
    #[inline]
    pub unsafe fn construct_truncate_kind(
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
        parameter: TruncateKind,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_TRUNCATE_KIND_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<Type> {
    #[inline]
    pub unsafe fn construct_type(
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
        parameter: Type,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_TYPE_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<TypedObjectStateInfo> {
    #[inline]
    pub unsafe fn construct_typed_object_state_info(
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
        parameter: TypedObjectStateInfo,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_TYPED_OBJECT_STATE_INFO_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<TypedStateValueInfo> {
    #[inline]
    pub unsafe fn construct_typed_state_value_info(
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
        parameter: TypedStateValueInfo,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_TYPED_STATE_VALUE_INFO_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<UseInfo> {
    #[inline]
    pub unsafe fn construct_use_info(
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
        parameter: UseInfo,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_USE_INFO_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<WasmElementInfo> {
    #[inline]
    pub unsafe fn construct_wasm_element_info(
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
        parameter: WasmElementInfo,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_WASM_ELEMENT_INFO_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<WasmFieldInfo> {
    #[inline]
    pub unsafe fn construct_wasm_field_info(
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
        parameter: WasmFieldInfo,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_WASM_FIELD_INFO_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<WasmTypeCheckConfig> {
    #[inline]
    pub unsafe fn construct_wasm_type_check_config(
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
        parameter: WasmTypeCheckConfig,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_WASM_TYPE_CHECK_CONFIG_VTABLE));
        self.m().parameter = parameter;
    }
}

impl Operator1<ValueType> {
    #[inline]
    pub unsafe fn construct_value_type(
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
        parameter: ValueType,
    ) {
        Operator::construct(
            self,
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
        self.m().vptr = Ptr::new(rt::table!(OPERATOR1_VALUE_TYPE_VTABLE));
        self.m().parameter = parameter;
    }
}

/// A templatized implementation of Operator that has one static parameter of
/// type {T} with the proper default equality and hashing functions.
pub static OPERATOR1_BOOL_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<bool>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<bool, OpEqualTo<bool>, OpHash<bool>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<bool>>());
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            (*p0).print_to_impl_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_STR_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<Ptr<i8>>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<Ptr<i8>, OpEqualTo<Ptr<i8>>, OpHash<Ptr<i8>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<Ptr<i8>>>());
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_4::<i8>() },
        print_to_impl: |p0, p1, p2| unsafe {
            (*p0).print_to_impl_ostream_3::<CharTraitsI8>(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream_3::<CharTraitsI8>(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_CALL_DESCRIPTOR_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<Ptr<CallDescriptor>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<Ptr<CallDescriptor>, OpEqualTo<Ptr<CallDescriptor>>, OpHash<Ptr<CallDescriptor>>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<Ptr<CallDescriptor>>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_4::<CallDescriptor>() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_call_descriptor(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream_4(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_ARRAY_TYPE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<Ptr<ArrayType>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<Ptr<ArrayType>, OpEqualTo<Ptr<ArrayType>>, OpHash<Ptr<ArrayType>>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<Ptr<ArrayType>>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_4::<ArrayType>() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_array_type(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream_4(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_F64_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<f64, OpEqualToF64, OpHashF64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<f64, OpEqualToF64, OpHashF64> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<f64, OpEqualToF64, OpHashF64>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_F32_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<f32, OpEqualToF32, OpHashF32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<f32, OpEqualToF32, OpHashF32> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<f32, OpEqualToF32, OpHashF32>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_I32_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<i32, OpEqualTo<i32>, OpHash<i32>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<i32>>());
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_i32() },
        print_to_impl: |p0, p1, p2| unsafe {
            (*p0).print_to_impl_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_ISIZE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<isize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<isize, OpEqualTo<isize>, OpHash<isize>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<isize>>());
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            (*p0).print_to_impl_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_U32_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<u32, OpEqualTo<u32>, OpHash<u32>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<u32>>());
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            (*p0).print_to_impl_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_USIZE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<usize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<usize, OpEqualTo<usize>, OpHash<usize>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<usize>>());
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            (*p0).print_to_impl_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_ATOMIC_MEMORY_ORDER_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<AtomicMemoryOrder>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<AtomicMemoryOrder, OpEqualTo<AtomicMemoryOrder>, OpHash<AtomicMemoryOrder>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<AtomicMemoryOrder>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_BRANCH_HINT_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<BranchHint>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<BranchHint, OpEqualTo<BranchHint>, OpHash<BranchHint>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<BranchHint>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_4::<BranchHint>() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_CONVERT_RECEIVER_MODE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ConvertReceiverMode>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<ConvertReceiverMode, OpEqualTo<ConvertReceiverMode>, OpHash<ConvertReceiverMode>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<ConvertReceiverMode>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_CREATE_ARGUMENTS_TYPE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CreateArgumentsType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<CreateArgumentsType, OpEqualTo<CreateArgumentsType>, OpHash<CreateArgumentsType>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<CreateArgumentsType>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_ELEMENTS_KIND_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ElementsKind>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<ElementsKind, OpEqualTo<ElementsKind>, OpHash<ElementsKind>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<ElementsKind>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_4::<ElementsKind>() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_EXTERNAL_ARRAY_TYPE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<u32, OpEqualTo<u32>, OpHash<u32>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<u32>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_4::<ExternalArrayType>() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_external_array_type(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_external_array_type(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_EXTERNAL_REFERENCE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ExternalReference>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<ExternalReference, OpEqualTo<ExternalReference>, OpHash<ExternalReference>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<ExternalReference>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_FLOAT64_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<Float64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<Float64, OpEqualTo<Float64>, OpHash<Float64>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<Float64>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_4::<Float64>() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_FEEDBACK_CELL_VTABLE: rt::Const<(rt::VTable<Operator1VtableFeedbackCell>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1VtableFeedbackCell {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1FeedbackCell>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream_3::<FeedbackCell>(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream_3::<FeedbackCell>(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_HEAP_OBJECT_VTABLE: rt::Const<(rt::VTable<Operator1VtableHeapObject>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1VtableHeapObject {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1HeapObject>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream_3::<HeapObject>(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream_3::<HeapObject>(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_MACHINE_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<MachineRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<
            MachineRepresentation,
            OpEqualTo<MachineRepresentation>,
            OpHash<MachineRepresentation>,
        > {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<MachineRepresentation>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_MACHINE_TYPE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<MachineType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<MachineType, OpEqualTo<MachineType>, OpHash<MachineType>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<MachineType>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_SILENCE_NAN_MODE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<SilenceNanMode>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<SilenceNanMode, OpEqualTo<SilenceNanMode>, OpHash<SilenceNanMode>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<SilenceNanMode>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_4::<SilenceNanMode>() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_MAP_REF_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ZoneCompactSet<MapRef>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<
            ZoneCompactSet<MapRef>,
            OpEqualTo<ZoneCompactSet<MapRef>>,
            OpHash<ZoneCompactSet<MapRef>>,
        > {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<ZoneCompactSet<MapRef>>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_4::<MapRef>() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream_3::<MapRef>(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream_3::<MapRef>(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_TRANSITION_AND_STORE_ELEMENT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<TransitionAndStoreElementParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        TransitionAndStoreElementParameters,
        OpEqualTo<TransitionAndStoreElementParameters>,
        OpHash<TransitionAndStoreElementParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<TransitionAndStoreElementParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_TRANSITION_AND_STORE_NON_NUMBER_ELEMENT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<TransitionAndStoreNonNumberElementParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        TransitionAndStoreNonNumberElementParameters,
        OpEqualTo<TransitionAndStoreNonNumberElementParameters>,
        OpHash<TransitionAndStoreNonNumberElementParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<TransitionAndStoreNonNumberElementParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_TRANSITION_AND_STORE_NUMBER_ELEMENT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<TransitionAndStoreNumberElementParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        TransitionAndStoreNumberElementParameters,
        OpEqualTo<TransitionAndStoreNumberElementParameters>,
        OpHash<TransitionAndStoreNumberElementParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<TransitionAndStoreNumberElementParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_ALLOCATE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<AllocateParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<AllocateParameters, OpEqualTo<AllocateParameters>, OpHash<AllocateParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<AllocateParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_ASSERT_NOT_NULL_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<AssertNotNullParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        AssertNotNullParameters,
        OpEqualTo<AssertNotNullParameters>,
        OpHash<AssertNotNullParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<AssertNotNullParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_ASSERT_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<AssertParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<AssertParameters, OpEqualTo<AssertParameters>, OpHash<AssertParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<AssertParameters>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_ATOMIC_LOAD_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<AtomicLoadParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<AtomicLoadParameters, OpEqualTo<AtomicLoadParameters>, OpHash<AtomicLoadParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<AtomicLoadParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_ATOMIC_OP_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<AtomicOpParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<AtomicOpParameters, OpEqualTo<AtomicOpParameters>, OpHash<AtomicOpParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<AtomicOpParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_ATOMIC_STORE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<AtomicStoreParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<
            AtomicStoreParameters,
            OpEqualTo<AtomicStoreParameters>,
            OpHash<AtomicStoreParameters>,
        > {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<AtomicStoreParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_BIGINT_OPERATION_HINT_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<BigIntOperationHint>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<BigIntOperationHint, OpEqualTo<BigIntOperationHint>, OpHash<BigIntOperationHint>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<BigIntOperationHint>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_BIGINT_OPERATION_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<BigIntOperationParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        BigIntOperationParameters,
        OpEqualTo<BigIntOperationParameters>,
        OpHash<BigIntOperationParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<BigIntOperationParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_BRANCH_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<BranchParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<BranchParameters, OpEqualTo<BranchParameters>, OpHash<BranchParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<BranchParameters>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_CALL_FORWARD_VARARGS_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CallForwardVarargsParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        CallForwardVarargsParameters,
        OpEqualTo<CallForwardVarargsParameters>,
        OpHash<CallForwardVarargsParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<CallForwardVarargsParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_CALL_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CallParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<CallParameters, OpEqualTo<CallParameters>, OpHash<CallParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<CallParameters>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_CALL_RUNTIME_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CallRuntimeParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<
            CallRuntimeParameters,
            OpEqualTo<CallRuntimeParameters>,
            OpHash<CallRuntimeParameters>,
        > {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<CallRuntimeParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_CHECK_BOUNDS_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CheckBoundsParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<
            CheckBoundsParameters,
            OpEqualTo<CheckBoundsParameters>,
            OpHash<CheckBoundsParameters>,
        > {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<CheckBoundsParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_CHECK_FLOAT64_HOLE_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CheckFloat64HoleParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        CheckFloat64HoleParameters,
        OpEqualTo<CheckFloat64HoleParameters>,
        OpHash<CheckFloat64HoleParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<CheckFloat64HoleParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_CHECK_FOR_MINUS_ZERO_MODE_VTABLE: rt::Const<
    (rt::VTable<Operator1Vtable<CheckForMinusZeroMode>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<CheckForMinusZeroMode, OpEqualTo<CheckForMinusZeroMode>, OpHash<CheckForMinusZeroMode>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<CheckForMinusZeroMode>>());
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_CHECK_HOMOMORPHIC_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CheckHomomorphicParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        CheckHomomorphicParameters,
        OpEqualTo<CheckHomomorphicParameters>,
        OpHash<CheckHomomorphicParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<CheckHomomorphicParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_CHECK_IF_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CheckIfParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<CheckIfParameters, OpEqualTo<CheckIfParameters>, OpHash<CheckIfParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<CheckIfParameters>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_CHECK_MAPS_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CheckMapsParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<CheckMapsParameters, OpEqualTo<CheckMapsParameters>, OpHash<CheckMapsParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<CheckMapsParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_CHECK_MINUS_ZERO_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CheckMinusZeroParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        CheckMinusZeroParameters,
        OpEqualTo<CheckMinusZeroParameters>,
        OpHash<CheckMinusZeroParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<CheckMinusZeroParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_CHECK_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CheckParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<CheckParameters, OpEqualTo<CheckParameters>, OpHash<CheckParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<CheckParameters>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_CHECK_TAGGED_INPUT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CheckTaggedInputParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        CheckTaggedInputParameters,
        OpEqualTo<CheckTaggedInputParameters>,
        OpHash<CheckTaggedInputParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<CheckTaggedInputParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_CLONE_OBJECT_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CloneObjectParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<
            CloneObjectParameters,
            OpEqualTo<CloneObjectParameters>,
            OpHash<CloneObjectParameters>,
        > {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<CloneObjectParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_CONSTRUCT_FORWARD_VARARGS_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<ConstructForwardVarargsParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        ConstructForwardVarargsParameters,
        OpEqualTo<ConstructForwardVarargsParameters>,
        OpHash<ConstructForwardVarargsParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<ConstructForwardVarargsParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_CONSTRUCT_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ConstructParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<ConstructParameters, OpEqualTo<ConstructParameters>, OpHash<ConstructParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<ConstructParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_CONTEXT_ACCESS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ContextAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<ContextAccess, OpEqualTo<ContextAccess>, OpHash<ContextAccess>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<ContextAccess>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_CREATE_ARRAY_ITERATOR_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CreateArrayIteratorParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        CreateArrayIteratorParameters,
        OpEqualTo<CreateArrayIteratorParameters>,
        OpHash<CreateArrayIteratorParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<CreateArrayIteratorParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_CREATE_ARRAY_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<CreateArrayParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<
            CreateArrayParameters,
            OpEqualTo<CreateArrayParameters>,
            OpHash<CreateArrayParameters>,
        > {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<CreateArrayParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_CREATE_BOUND_FUNCTION_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CreateBoundFunctionParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        CreateBoundFunctionParameters,
        OpEqualTo<CreateBoundFunctionParameters>,
        OpHash<CreateBoundFunctionParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<CreateBoundFunctionParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_CREATE_COLLECTION_ITERATOR_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CreateCollectionIteratorParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        CreateCollectionIteratorParameters,
        OpEqualTo<CreateCollectionIteratorParameters>,
        OpHash<CreateCollectionIteratorParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<CreateCollectionIteratorParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_CREATE_FUNCTION_CONTEXT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CreateFunctionContextParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        CreateFunctionContextParameters,
        OpEqualTo<CreateFunctionContextParameters>,
        OpHash<CreateFunctionContextParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<CreateFunctionContextParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_CREATE_GENERATOR_OBJECT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CreateGeneratorObjectParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        CreateGeneratorObjectParameters,
        OpEqualTo<CreateGeneratorObjectParameters>,
        OpHash<CreateGeneratorObjectParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<CreateGeneratorObjectParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_CREATE_LITERAL_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<CreateLiteralParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        CreateLiteralParameters,
        OpEqualTo<CreateLiteralParameters>,
        OpHash<CreateLiteralParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<CreateLiteralParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_DEFINE_NAMED_OWN_PROPERTY_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<DefineNamedOwnPropertyParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        DefineNamedOwnPropertyParameters,
        OpEqualTo<DefineNamedOwnPropertyParameters>,
        OpHash<DefineNamedOwnPropertyParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<DefineNamedOwnPropertyParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_DEOPTIMIZE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<DeoptimizeParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<DeoptimizeParameters, OpEqualTo<DeoptimizeParameters>, OpHash<DeoptimizeParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<DeoptimizeParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_3() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_ELEMENT_ACCESS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ElementAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<ElementAccess, OpEqualTo<ElementAccess>, OpHash<ElementAccess>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<ElementAccess>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_ELEMENTS_TRANSITION_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ElementsTransition>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<ElementsTransition, OpEqualTo<ElementsTransition>, OpHash<ElementsTransition>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<ElementsTransition>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_3() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_ELEMENTS_TRANSITION_WITH_MULTIPLE_SOURCES_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<ElementsTransitionWithMultipleSources>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        ElementsTransitionWithMultipleSources,
        OpEqualTo<ElementsTransitionWithMultipleSources>,
        OpHash<ElementsTransitionWithMultipleSources>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<ElementsTransitionWithMultipleSources>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_EMBEDDED_HINT_PARAMETER_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<EmbeddedHintParameter>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<
            EmbeddedHintParameter,
            OpEqualTo<EmbeddedHintParameter>,
            OpHash<EmbeddedHintParameter>,
        > {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<EmbeddedHintParameter>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_EXIT_MACHINE_GRAPH_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<ExitMachineGraphParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        ExitMachineGraphParameters,
        OpEqualTo<ExitMachineGraphParameters>,
        OpHash<ExitMachineGraphParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<ExitMachineGraphParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_FAST_API_CALL_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<FastApiCallParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<
            FastApiCallParameters,
            OpEqualTo<FastApiCallParameters>,
            OpHash<FastApiCallParameters>,
        > {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<FastApiCallParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_FEEDBACK_PARAMETER_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<FeedbackParameter>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<FeedbackParameter, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<FeedbackParameter>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_FEEDBACK_SOURCE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<FeedbackSource>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<FeedbackSource, OpEqualTo<FeedbackSource>, OpHash<FeedbackSource>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<FeedbackSource>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_FIELD_ACCESS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<FieldAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<FieldAccess, OpEqualTo<FieldAccess>, OpHash<FieldAccess>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<FieldAccess>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_field_access(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_FOR_IN_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ForInParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<ForInParameters, OpEqualTo<ForInParameters>, OpHash<ForInParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<ForInParameters>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_FOR_OF_NEXT_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ForOfNextParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<ForOfNextParameters, OpEqualTo<ForOfNextParameters>, OpHash<ForOfNextParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<ForOfNextParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_FRAME_STATE_INFO_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<FrameStateInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<FrameStateInfo, OpEqualTo<FrameStateInfo>, OpHash<FrameStateInfo>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<FrameStateInfo>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_GET_ITERATOR_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<GetIteratorParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<
            GetIteratorParameters,
            OpEqualTo<GetIteratorParameters>,
            OpHash<GetIteratorParameters>,
        > {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<GetIteratorParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_GET_TEMPLATE_OBJECT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<GetTemplateObjectParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        GetTemplateObjectParameters,
        OpEqualTo<GetTemplateObjectParameters>,
        OpHash<GetTemplateObjectParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<GetTemplateObjectParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_GROW_FAST_ELEMENTS_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<GrowFastElementsParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        GrowFastElementsParameters,
        OpEqualTo<GrowFastElementsParameters>,
        OpHash<GrowFastElementsParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<GrowFastElementsParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_IF_VALUE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<IfValueParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<IfValueParameters, OpEqualTo<IfValueParameters>, OpHash<IfValueParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<IfValueParameters>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_JS_WASM_CALL_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<JSWasmCallParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<JSWasmCallParameters, OpEqualTo<JSWasmCallParameters>, OpHash<JSWasmCallParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<JSWasmCallParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_LOAD_DICTIONARY_FIELD_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<LoadDictionaryFieldParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        LoadDictionaryFieldParameters,
        OpEqualTo<LoadDictionaryFieldParameters>,
        OpHash<LoadDictionaryFieldParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<LoadDictionaryFieldParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_LOAD_GLOBAL_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<LoadGlobalParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<LoadGlobalParameters, OpEqualTo<LoadGlobalParameters>, OpHash<LoadGlobalParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<LoadGlobalParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_LOAD_LANE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<LoadLaneParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<LoadLaneParameters, OpEqualTo<LoadLaneParameters>, OpHash<LoadLaneParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<LoadLaneParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_LOAD_TRANSFORM_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<LoadTransformParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        LoadTransformParameters,
        OpEqualTo<LoadTransformParameters>,
        OpHash<LoadTransformParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<LoadTransformParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_LOAD_TRUSTED_POINTER_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<LoadTrustedPointerParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        LoadTrustedPointerParameters,
        OpEqualTo<LoadTrustedPointerParameters>,
        OpHash<LoadTrustedPointerParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<LoadTrustedPointerParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_NAMED_ACCESS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<NamedAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<NamedAccess, OpEqualTo<NamedAccess>, OpHash<NamedAccess>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<NamedAccess>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_NEW_ARGUMENTS_ELEMENTS_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<NewArgumentsElementsParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        NewArgumentsElementsParameters,
        OpEqualTo<NewArgumentsElementsParameters>,
        OpHash<NewArgumentsElementsParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<NewArgumentsElementsParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_NUMBER_OPERATION_HINT_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<NumberOperationHint>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<NumberOperationHint, OpEqualTo<NumberOperationHint>, OpHash<NumberOperationHint>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<NumberOperationHint>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_NUMBER_OPERATION_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<NumberOperationParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        NumberOperationParameters,
        OpEqualTo<NumberOperationParameters>,
        OpHash<NumberOperationParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<NumberOperationParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_OBJECT_ACCESS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ObjectAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<ObjectAccess, OpEqualTo<ObjectAccess>, OpHash<ObjectAccess>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<ObjectAccess>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_OBJECT_STATE_INFO_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ObjectStateInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<ObjectStateInfo, OpEqualTo<ObjectStateInfo>, OpHash<ObjectStateInfo>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<ObjectStateInfo>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_PARAMETER_INFO_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ParameterInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<ParameterInfo, OpEqualTo<ParameterInfo>, OpHash<ParameterInfo>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<ParameterInfo>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_PROPERTY_ACCESS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<PropertyAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<PropertyAccess, OpEqualTo<PropertyAccess>, OpHash<PropertyAccess>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<PropertyAccess>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_REGION_OBSERVABILITY_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<RegionObservability>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<RegionObservability, OpEqualTo<RegionObservability>, OpHash<RegionObservability>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<RegionObservability>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_RELOCATABLE_PTR_CONSTANT_INFO_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<RelocatablePtrConstantInfo>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        RelocatablePtrConstantInfo,
        OpEqualTo<RelocatablePtrConstantInfo>,
        OpHash<RelocatablePtrConstantInfo>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<RelocatablePtrConstantInfo>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_SL_VERIFIER_HINT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<SLVerifierHintParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        SLVerifierHintParameters,
        OpEqualTo<SLVerifierHintParameters>,
        OpHash<SLVerifierHintParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<SLVerifierHintParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_SCOPE_INFO_REF_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ScopeInfoRef>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<ScopeInfoRef, OpEqualTo<ScopeInfoRef>, OpHash<ScopeInfoRef>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<ScopeInfoRef>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_SELECT_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<SelectParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<SelectParameters, OpEqualTo<SelectParameters>, OpHash<SelectParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<SelectParameters>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_SET_PROTOTYPE_PROPERTIES_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<SetPrototypePropertiesParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        SetPrototypePropertiesParameters,
        OpEqualTo<SetPrototypePropertiesParameters>,
        OpHash<SetPrototypePropertiesParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<SetPrototypePropertiesParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_SHARED_FUNCTION_INFO_REF_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<SharedFunctionInfoRef>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<
            SharedFunctionInfoRef,
            OpEqualTo<SharedFunctionInfoRef>,
            OpHash<SharedFunctionInfoRef>,
        > {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<SharedFunctionInfoRef>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_shared_function_info_ref() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_shared_function_info_ref(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_shared_function_info_ref(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_SHIFT_KIND_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ShiftKind>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<ShiftKind, OpEqualTo<ShiftKind>, OpHash<ShiftKind>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<ShiftKind>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_S128_IMMEDIATE_PARAMETER_VTABLE: rt::Const<
    (rt::VTable<Operator1Vtable<S128ImmediateParameter>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<S128ImmediateParameter, OpEqualTo<S128ImmediateParameter>, OpHash<S128ImmediateParameter>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<S128ImmediateParameter>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_s128_immediate_parameter() },
        print_to_impl: |p0, p1, p2| unsafe {
            (*p0).print_to_impl_s128_immediate_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_s128_immediate_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_SPARSE_INPUT_MASK_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<SparseInputMask>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<SparseInputMask, OpEqualTo<SparseInputMask>, OpHash<SparseInputMask>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<SparseInputMask>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_SPECULATIVE_BIGINT_AS_N_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<SpeculativeBigIntAsNParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        SpeculativeBigIntAsNParameters,
        OpEqualTo<SpeculativeBigIntAsNParameters>,
        OpHash<SpeculativeBigIntAsNParameters>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<SpeculativeBigIntAsNParameters>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe {
            (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_STACK_CHECK_KIND_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<StackCheckKind>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<StackCheckKind, OpEqualTo<StackCheckKind>, OpHash<StackCheckKind>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<StackCheckKind>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_STACK_SLOT_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<StackSlotRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        StackSlotRepresentation,
        OpEqualTo<StackSlotRepresentation>,
        OpHash<StackSlotRepresentation>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<StackSlotRepresentation>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_STORE_GLOBAL_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<StoreGlobalParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<
            StoreGlobalParameters,
            OpEqualTo<StoreGlobalParameters>,
            OpHash<StoreGlobalParameters>,
        > {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<StoreGlobalParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_STORE_LANE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<StoreLaneParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<StoreLaneParameters, OpEqualTo<StoreLaneParameters>, OpHash<StoreLaneParameters>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<StoreLaneParameters>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_STORE_PAIR_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<Operator1Vtable<StorePairRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<
        StorePairRepresentation,
        OpEqualTo<StorePairRepresentation>,
        OpHash<StorePairRepresentation>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<Operator1<StorePairRepresentation>>(),
            );
        },
        equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code_store_pair_representation() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_STORE_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<StoreRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<StoreRepresentation, OpEqualTo<StoreRepresentation>, OpHash<StoreRepresentation>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<StoreRepresentation>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_TO_OBJECT_MODE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ToObjectMode>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<ToObjectMode, OpEqualTo<ToObjectMode>, OpHash<ToObjectMode>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<ToObjectMode>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_TRAP_ID_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<i32, OpEqualTo<i32>, OpHash<i32>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<i32>>());
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_TRUNCATE_KIND_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<TruncateKind>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<TruncateKind, OpEqualTo<TruncateKind>, OpHash<TruncateKind>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<TruncateKind>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_TYPE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<Type>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Operator1Vtable::<Type, OpEqualTo<Type>, OpHash<Type>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<Type>>());
        },
        equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { (*p0).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
        _of: PhantomData,
    },
},));

pub static OPERATOR1_TYPED_OBJECT_STATE_INFO_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<TypedObjectStateInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<TypedObjectStateInfo, OpEqualTo<TypedObjectStateInfo>, OpHash<TypedObjectStateInfo>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<TypedObjectStateInfo>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_TYPED_STATE_VALUE_INFO_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<TypedStateValueInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<TypedStateValueInfo, OpEqualTo<TypedStateValueInfo>, OpHash<TypedStateValueInfo>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<TypedStateValueInfo>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_USE_INFO_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<UseInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<UseInfo, OpEqualTo<UseInfo>, OpHash<UseInfo>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<UseInfo>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_WASM_ELEMENT_INFO_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<WasmElementInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<WasmElementInfo, OpEqualTo<WasmElementInfo>, OpHash<WasmElementInfo>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<WasmElementInfo>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_WASM_FIELD_INFO_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<WasmFieldInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<WasmFieldInfo, OpEqualTo<WasmFieldInfo>, OpHash<WasmFieldInfo>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<WasmFieldInfo>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_WASM_TYPE_CHECK_CONFIG_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<WasmTypeCheckConfig>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<Operator1<WasmTypeCheckConfig>>(),
                );
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                (*p0).print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                (*p0).print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            _of: PhantomData,
        },
    },));

pub static OPERATOR1_VALUE_TYPE_VTABLE: rt::Const<(rt::VTable<Operator1Vtable<ValueType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Operator1Vtable::<ValueType, OpEqualTo<ValueType>, OpHash<ValueType>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Operator1<ValueType>>());
            },
            equals: |p0, p1| unsafe { (*p0).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { (*p0).hash_code_4::<ValueType>() },
            print_to_impl: |p0, p1, p2| unsafe { (*p0).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
            _of: PhantomData,
        },
    },));

#[inline(always)]
pub unsafe fn check_range_u8(val: usize) -> u8 {
    // The getters on Operator for input and output counts currently return int.
    // Thus check that the given value fits in the integer range.
    // TODO(titzer): Remove this check once the getters return size_t.
    let _cmp = val <= (u8::MAX as usize).min(MAX_INT as usize);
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
    let _cmp = val <= (u32::MAX as usize).min(MAX_INT as usize);
    rt::check!(
        _cmp,
        v8_fatal,
        c"val <= std::min(static_cast<size_t>(std::numeric_limits<N>::max()), static_cast<size_t>(kMaxInt))"
    );
    val as u32
}
