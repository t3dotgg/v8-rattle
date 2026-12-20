// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/fast-api-calls.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::{
    CFunctionInfo, CTypeInfo_Type, FastApiCallbackOptions, c_type_info_flags, c_type_info_type,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::cpu_features::{CpuFeatures, SSE4_2};
use crate::src::codegen::external_reference::{ExternalReference, ExternalReference_Type};
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::codegen::signature::SignatureBuilder_MachineSignature_MachineType;
use crate::src::compiler::graph_assembler::{GraphAssembler, GraphAssemblerLabel_0, GraphAssemblerLabel_1};
use crate::src::compiler::heap_refs::FunctionTemplateInfoRef;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_operator::StoreRepresentation;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::FastApiCallFunction;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::src::copies::base::flags::{Flags_Property_u8, base_Flags_Flag_u32_e813d};
use crate::src::copies::lib::__functional::function::{
    __Cr_function_fn_0bbaf, __Cr_function_fn_1025d, __Cr_function_fn_93622, __Cr_function_fn_a4676,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::flags::flags::v8_flags;
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, ElementsKind, FLOAT32_ELEMENTS, FLOAT64_ELEMENTS, INT32_ELEMENTS,
    UINT32_ELEMENTS, UINT8_ELEMENTS,
};
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector_CFunctionInfoWithDetails;
use std::mem::offset_of;

pub unsafe fn GetTypedArrayElementsKind(type_: CTypeInfo_Type) -> ElementsKind {
    match type_ {
        c_type_info_type::kUint8 => return UINT8_ELEMENTS,
        c_type_info_type::kInt32 => return INT32_ELEMENTS,
        c_type_info_type::kUint32 => return UINT32_ELEMENTS,
        c_type_info_type::kInt64 => return BIGINT64_ELEMENTS,
        c_type_info_type::kUint64 => return BIGUINT64_ELEMENTS,
        c_type_info_type::kFloat32 => return FLOAT32_ELEMENTS,
        c_type_info_type::kFloat64 => return FLOAT64_ELEMENTS,
        c_type_info_type::kVoid
        | c_type_info_type::kSeqOneByteString
        | c_type_info_type::kBool
        | c_type_info_type::kPointer
        | c_type_info_type::kV8Value
        | c_type_info_type::kApiObject
        | c_type_info_type::kAny => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn CanOptimizeFastSignature(c_signature: *const CFunctionInfo) -> bool {
    let mut i: u32 = 0;
    while i < (*c_signature).ArgumentCount() {
        // Clamp lowering in FastApiCallLoweringReducer uses rounding.
        let flags: u8 = (*CFunctionInfo::ArgumentInfo(c_signature, i)).GetFlags();
        if (flags & c_type_info_flags::kClampBit) != 0 {
            return CpuFeatures::IsSupported(SSE4_2);
        }
        i = i.wrapping_add(1);
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallBuilder {
    pub isolate_: *mut Isolate,
    pub graph_: *mut TFGraph,
    pub graph_assembler_: *mut GraphAssembler,
    pub get_parameter_: *const __Cr_function_fn_0bbaf,
    pub convert_return_value_: *const __Cr_function_fn_1025d,
    pub initialize_options_: *const __Cr_function_fn_93622,
    pub generate_slow_api_call_: *const __Cr_function_fn_a4676,
}

impl FastApiCallBuilder {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        graph: *mut TFGraph,
        graph_assembler: *mut GraphAssembler,
        get_parameter: *const __Cr_function_fn_0bbaf,
        convert_return_value: *const __Cr_function_fn_1025d,
        initialize_options: *const __Cr_function_fn_93622,
        generate_slow_api_call: *const __Cr_function_fn_a4676,
    ) -> Self {
        Self {
            isolate_: isolate,
            graph_: graph,
            graph_assembler_: graph_assembler,
            get_parameter_: get_parameter,
            convert_return_value_: convert_return_value,
            initialize_options_: initialize_options,
            generate_slow_api_call_: generate_slow_api_call,
        }
    }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph_ }

    #[inline]
    pub unsafe fn gasm(this: *const Self) -> *mut GraphAssembler { (*this).graph_assembler_ }

    pub unsafe fn WrapFastCall(
        this: *mut Self,
        call_descriptor: *const CallDescriptor,
        inputs_size: i32,
        inputs: *mut *mut Node,
        target: *mut Node,
        c_signature: *const CFunctionInfo,
        c_arg_count: i32,
        stack_slot: *mut Node,
    ) -> *mut Node {
        // CPU profiler support
        let target_address = GraphAssembler::IsolateField(Self::gasm(this), isolate_field_id::kFastApiCallTarget);
        GraphAssembler::Store(
            Self::gasm(this),
            StoreRepresentation::new(MachineType::PointerRepresentation(), kNoWriteBarrier),
            target_address,
            0,
            GraphAssembler::BitcastTaggedToWord(Self::gasm(this), target),
        );
        // Update effect and control
        if !stack_slot.is_null() {
            *inputs.offset(c_arg_count.wrapping_add(1) as isize) = stack_slot;
            *inputs.offset(c_arg_count.wrapping_add(2) as isize) =
                GraphAssembler::effect(Self::gasm(this)).base.to_Node_ptr();
            *inputs.offset(c_arg_count.wrapping_add(3) as isize) =
                GraphAssembler::control(Self::gasm(this)).base.to_Node_ptr();
        } else {
            *inputs.offset(c_arg_count.wrapping_add(1) as isize) =
                GraphAssembler::effect(Self::gasm(this)).base.to_Node_ptr();
            *inputs.offset(c_arg_count.wrapping_add(2) as isize) =
                GraphAssembler::control(Self::gasm(this)).base.to_Node_ptr();
        }
        // Create the fast call
        let call: *mut Node =
            GraphAssembler::Call_CallDescriptor_ptr(Self::gasm(this), call_descriptor, inputs_size, inputs)
                .to_Node_ptr();
        GraphAssembler::Store(
            Self::gasm(this),
            StoreRepresentation::new(MachineType::PointerRepresentation(), kNoWriteBarrier),
            target_address,
            0,
            GraphAssembler::IntPtrConstant(Self::gasm(this), 0),
        );
        call
    }

    pub unsafe fn PropagateException(this: *mut Self) {
        let fun_id: Runtime_FunctionId = Runtime::kPropagateException;
        let fun = Runtime::FunctionForId(fun_id);
        let call_descriptor = Linkage::GetRuntimeCallDescriptor(
            TFGraph::zone(Self::graph(this)),
            fun_id,
            (*fun).nargs as i32,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            LazyDeoptOnThrow::new(false),
        );
        // The CEntryStub is loaded from the IsolateRoot so that generated code is
        // Isolate independent. At the moment this is only done for CEntryStub(1).
        let isolate_root = GraphAssembler::LoadRootRegister(Self::gasm(this));
        let centry_id: Builtin = builtin::WasmCEntry;
        let builtin_slot_offset = IsolateData::BuiltinSlotOffset(centry_id);
        let centry_stub =
            GraphAssembler::Load(Self::gasm(this), MachineType::Pointer(), isolate_root, builtin_slot_offset);
        rt::large!(inputs, [*mut Node; 6]);
        let mut count: i32 = 0;
        let v_1 = count;
        count = v_1.wrapping_add(1);
        *(inputs as *mut *mut Node).offset(v_1 as isize) = centry_stub;
        *(inputs as *mut *mut Node).offset({
            let v_2 = count;
            count = v_2.wrapping_add(1);
            v_2
        } as isize) = GraphAssembler::ExternalConstant(Self::gasm(this), ExternalReference::Create(fun_id));
        *(inputs as *mut *mut Node).offset({
            let v_3 = count;
            count = v_3.wrapping_add(1);
            v_3
        } as isize) = GraphAssembler::Int32Constant(Self::gasm(this), (*fun).nargs as i32);
        *(inputs as *mut *mut Node).offset({
            let v_4 = count;
            count = v_4.wrapping_add(1);
            v_4
        } as isize) = GraphAssembler::IntPtrConstant(Self::gasm(this), 0);
        let v_5 = count;
        count = v_5.wrapping_add(1);
        *(inputs as *mut *mut Node).offset(v_5 as isize) = GraphAssembler::effect(Self::gasm(this)).base.to_Node_ptr();
        let v_6 = count;
        count = v_6.wrapping_add(1);
        *(inputs as *mut *mut Node).offset(v_6 as isize) = GraphAssembler::control(Self::gasm(this)).base.to_Node_ptr();
        GraphAssembler::Call_CallDescriptor_ptr(Self::gasm(this), call_descriptor, count, inputs as *mut *mut Node);
    }

    pub unsafe fn Build(this: *mut Self, c_function: FastApiCallFunction, data_argument: *mut Node) -> *mut Node {
        let c_signature = c_function.signature;
        let c_arg_count = (*c_signature).ArgumentCount() as i32;
        // Hint to fast path.
        rt::large!(if_success, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(if_success, Self::gasm(this));
        rt::large!(if_error, GraphAssemblerLabel_0);
        GraphAssembler::MakeDeferredLabel(if_error, Self::gasm(this));
        let kFastTargetAddressInputIndex: i32 = 0;
        let kFastTargetAddressInputCount: i32 = 1;
        let kEffectAndControlInputCount: i32 = 2;
        let extra_input_count: i32 =
            kEffectAndControlInputCount.wrapping_add(if (*c_signature).HasOptions() { 1 } else { 0 });
        let inputs = Zone::internal_AllocateArray_Node_ptr_Node_ptr_array_usize_115_42a0f(
            TFGraph::zone(Self::graph(this)),
            kFastTargetAddressInputCount.wrapping_add(c_arg_count).wrapping_add(extra_input_count) as usize,
        );
        let ref_type: ExternalReference_Type = ExternalReference::FAST_C_CALL;
        // The inputs to {Call} node for the fast call look like:
        // [fast callee, receiver, ... C arguments, [optional Options], effect,
        //  control].
        //
        // The first input node represents the target address for the fast call.
        // If the function is not overloaded (c_functions.size() == 1) this is the
        // address associated to the first and only element in the c_functions vector.
        // If there are multiple overloads the value of this input will be set later
        // with a Phi node created by AdaptOverloadedFastCallArgument.
        *inputs.offset(kFastTargetAddressInputIndex as isize) = GraphAssembler::ExternalConstant(
            Self::gasm(this),
            ExternalReference::Create_usize(c_function.address, ref_type),
        );
        for i in 0..c_arg_count {
            *inputs.offset(i.wrapping_add(kFastTargetAddressInputCount) as isize) =
                __Cr_function_fn_0bbaf::call((*this).get_parameter_, i, if_error);
        }
        let mut builder = SignatureBuilder_MachineSignature_MachineType::new_Zone(
            TFGraph::zone(Self::graph(this)),
            1,
            c_arg_count.wrapping_add(if (*c_signature).HasOptions() { 1 } else { 0 }) as usize,
        );
        let return_type = MachineType::TypeForCType(*CFunctionInfo::ReturnInfo(c_signature));
        SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, return_type);
        for i in 0..c_arg_count {
            let type_ = *CFunctionInfo::ArgumentInfo(c_signature, i as u32);
            let machine_type = MachineType::TypeForCType(type_);
            SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, machine_type);
        }
        let mut stack_slot: *mut Node = std::ptr::null_mut::<Node>();
        if (*c_signature).HasOptions() {
            let kAlign = align_of::<FastApiCallbackOptions>() as i32;
            let kSize = size_of::<FastApiCallbackOptions>() as i32;
            // If this check fails, you've probably added new fields to
            // v8::FastApiCallbackOptions, which means you'll need to write code
            // that initializes and reads from them too.
            stack_slot = GraphAssembler::StackSlot(Self::gasm(this), kSize, kAlign, false).to_Node_ptr();
            GraphAssembler::Store(
                Self::gasm(this),
                StoreRepresentation::new(MachineType::PointerRepresentation(), kNoWriteBarrier),
                stack_slot,
                offset_of!(FastApiCallbackOptions, isolate) as i32,
                GraphAssembler::ExternalConstant(Self::gasm(this), ExternalReference::isolate_address()),
            );
            let data_argument_to_pass = GraphAssembler::AdaptLocalArgument(Self::gasm(this), data_argument);
            let data_offset = offset_of!(FastApiCallbackOptions, data_) as i32;
            GraphAssembler::Store(
                Self::gasm(this),
                StoreRepresentation::new(MachineType::PointerRepresentation(), kNoWriteBarrier),
                stack_slot,
                data_offset,
                data_argument_to_pass,
            );
            __Cr_function_fn_93622::call((*this).initialize_options_, stack_slot);
            SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
        }
        let call_descriptor = Linkage::GetSimplifiedCDescriptor(
            TFGraph::zone(Self::graph(this)),
            SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder),
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            Flags_Property_u8::new_Property(Operator::kNoThrow),
        );
        let c_call_result = Self::WrapFastCall(
            this,
            call_descriptor,
            c_arg_count.wrapping_add(extra_input_count).wrapping_add(1),
            inputs,
            *inputs.add(0),
            c_signature,
            c_arg_count,
            stack_slot,
        );
        let exception = GraphAssembler::Load(
            Self::gasm(this),
            MachineType::IntPtr(),
            GraphAssembler::IsolateField(Self::gasm(this), isolate_field_id::kException),
            0,
        );
        let the_hole = GraphAssembler::Load(
            Self::gasm(this),
            MachineType::IntPtr(),
            GraphAssembler::LoadRootRegister(Self::gasm(this)),
            IsolateData::root_slot_offset(root_index::kTheHoleValue),
        );
        rt::large!(throw_label, GraphAssemblerLabel_0);
        GraphAssembler::MakeDeferredLabel(throw_label, Self::gasm(this));
        rt::large!(done, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(done, Self::gasm(this));
        GraphAssembler::GotoIfNot(
            Self::gasm(this),
            GraphAssembler::IntPtrEqual(Self::gasm(this), exception, the_hole),
            throw_label,
        );
        GraphAssembler::Goto(Self::gasm(this), done);
        GraphAssembler::Bind_0(Self::gasm(this), throw_label);
        Self::PropagateException(this);
        GraphAssembler::Unreachable(Self::gasm(this));
        GraphAssembler::Bind_0(Self::gasm(this), done);
        let fast_call_result = __Cr_function_fn_1025d::call((*this).convert_return_value_, c_signature, c_call_result);
        let mut merge = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut merge,
            Self::gasm(this),
            machine_representation::kTagged,
        );
        GraphAssembler::Goto(Self::gasm(this), if_success);
        // We need to generate a fallback (both fast and slow call) in case
        // the generated code might fail, in case e.g. a Smi was passed where
        // a JSObject was expected and an error must be thrown
        if GraphAssemblerLabel_0::IsUsed(if_error) {
            GraphAssembler::Bind_0(Self::gasm(this), if_error);
            let slow_call_result = __Cr_function_fn_a4676::call((*this).generate_slow_api_call_);
            GraphAssembler::Goto_Node_ptr(Self::gasm(this), &raw mut merge, slow_call_result);
        }
        GraphAssembler::Bind_0(Self::gasm(this), if_success);
        GraphAssembler::Goto_Node_ptr(Self::gasm(this), &raw mut merge, fast_call_result);
        GraphAssembler::Bind_1(Self::gasm(this), &raw mut merge);
        GraphAssemblerLabel_1::PhiAt(&raw mut merge, 0)
    }
}

pub unsafe fn BuildFastApiCall(
    isolate: *mut Isolate,
    graph: *mut TFGraph,
    graph_assembler: *mut GraphAssembler,
    c_function: FastApiCallFunction,
    data_argument: *mut Node,
    get_parameter: *const __Cr_function_fn_0bbaf,
    convert_return_value: *const __Cr_function_fn_1025d,
    initialize_options: *const __Cr_function_fn_93622,
    generate_slow_api_call: *const __Cr_function_fn_a4676,
) -> *mut Node {
    let mut builder = FastApiCallBuilder::new(
        isolate,
        graph,
        graph_assembler,
        get_parameter,
        convert_return_value,
        initialize_options,
        generate_slow_api_call,
    );
    FastApiCallBuilder::Build(&raw mut builder, c_function, data_argument)
}

pub unsafe fn GetFastApiCallTarget(
    broker: *mut JSHeapBroker,
    function_template_info: FunctionTemplateInfoRef,
    arg_count: usize,
) -> FastApiCallFunction {
    if !(*v8_flags.p()).turbo_fast_api_calls.to_bool() {
        return FastApiCallFunction { address: 0, signature: std::ptr::null::<CFunctionInfo>() };
    }
    let mut overloads = rt::room!(ZoneVector_CFunctionInfoWithDetails);
    FunctionTemplateInfoRef::c_functions_with_signatures(&raw mut overloads, &raw const function_template_info, broker);
    let overloads_count = ZoneVector_CFunctionInfoWithDetails::size(&raw const overloads);
    // Only considers entries whose type list length matches arg_count.
    for i in 0..overloads_count {
        let c_signature = (*ZoneVector_CFunctionInfoWithDetails::op_index_const(&raw const overloads, i)).signature;
        let len = (*c_signature).ArgumentCount().wrapping_sub(GetFastApiCallTarget_kReceiver as u32) as usize;
        let optimize_to_fast_call: bool = len == arg_count && CanOptimizeFastSignature(c_signature);
        if optimize_to_fast_call {
            return FastApiCallFunction {
                address: (*ZoneVector_CFunctionInfoWithDetails::op_index_const(&raw const overloads, i)).address,
                signature: c_signature,
            };
        }
    }
    FastApiCallFunction { address: 0, signature: std::ptr::null::<CFunctionInfo>() }
}

pub const GetFastApiCallTarget_kReceiver: i32 = 1;
