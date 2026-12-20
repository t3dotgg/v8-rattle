// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/fast-api-calls.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::{
    CFunctionInfo, CTypeInfoFlags, CTypeInfoType, FastApiCallbackOptions, c_type_info_type,
};
use crate::lib::array::{array, array_0, array_0_2};
use crate::lib::functional::{__policy_storage, function, function_2, function_4};
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::signature::{MachineSignature, SignatureBuilder};
use crate::src::compiler::graph_assembler::{GraphAssembler, GraphAssemblerLabel, GraphAssemblerLabel0};
use crate::src::compiler::heap_refs::{CFunctionInfoWithDetails, FunctionTemplateInfoRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_operator::StoreRepresentation;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::simplified_operator::FastApiCallFunction;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

pub unsafe fn get_typed_array_elements_kind(type_: CTypeInfoType) -> ElementsKind {
    match type_ {
        c_type_info_type::UINT8 => return ElementsKind::UINT8_ELEMENTS,
        c_type_info_type::INT32 => return ElementsKind::INT32_ELEMENTS,
        c_type_info_type::UINT32 => return ElementsKind::UINT32_ELEMENTS,
        c_type_info_type::INT64 => return ElementsKind::BIGINT64_ELEMENTS,
        c_type_info_type::UINT64 => return ElementsKind::BIGUINT64_ELEMENTS,
        c_type_info_type::FLOAT32 => return ElementsKind::FLOAT32_ELEMENTS,
        c_type_info_type::FLOAT64 => return ElementsKind::FLOAT64_ELEMENTS,
        c_type_info_type::VOID
        | c_type_info_type::SEQ_ONE_BYTE_STRING
        | c_type_info_type::BOOL
        | c_type_info_type::POINTER
        | c_type_info_type::V8_VALUE
        | c_type_info_type::API_OBJECT
        | c_type_info_type::ANY => {
            unreachable!();
        }
        _ => {}
    }
    unreachable!()
}

pub unsafe fn can_optimize_fast_signature(c_signature: *const CFunctionInfo) -> bool {
    let mut i: u32 = 0;
    while i < (*c_signature).argument_count() {
        // Clamp lowering in FastApiCallLoweringReducer uses rounding.
        let flags = (*CFunctionInfo::argument_info(c_signature, i)).get_flags() as u8;
        if (flags as i32 & CTypeInfoFlags::ClampBit as i32) != 0 {
            return CpuFeatures::is_supported(CpuFeature::SSE4_2);
        }
        i = i.wrapping_add(1);
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallBuilder {
    pub isolate: *mut Isolate,
    pub graph: *mut TFGraph,
    pub graph_assembler: *mut GraphAssembler,
    pub get_parameter: *const function_4<i32, *mut GraphAssemblerLabel0, *mut Node>,
    pub convert_return_value: *const function_4<*const CFunctionInfo, *mut Node, *mut Node>,
    pub initialize_options: *const function<*const __policy_storage, *mut Node>,
    pub generate_slow_api_call: *const function_2<*mut Node>,
}

impl FastApiCallBuilder {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        graph: *mut TFGraph,
        graph_assembler: *mut GraphAssembler,
        get_parameter: *const function_4<i32, *mut GraphAssemblerLabel0, *mut Node>,
        convert_return_value: *const function_4<*const CFunctionInfo, *mut Node, *mut Node>,
        initialize_options: *const function<*const __policy_storage, *mut Node>,
        generate_slow_api_call: *const function_2<*mut Node>,
    ) -> Self {
        Self {
            isolate,
            graph,
            graph_assembler,
            get_parameter,
            convert_return_value,
            initialize_options,
            generate_slow_api_call,
        }
    }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph }

    #[inline]
    pub unsafe fn gasm(this: *const Self) -> *mut GraphAssembler { (*this).graph_assembler }

    pub unsafe fn wrap_fast_call(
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
        let target_address = GraphAssembler::isolate_field(Self::gasm(this), IsolateFieldId::FastApiCallTarget);
        GraphAssembler::store_i32(
            Self::gasm(this),
            StoreRepresentation::new(MachineType::PointerRepresentation(), WriteBarrierKind::NoWriteBarrier),
            target_address,
            0,
            GraphAssembler::bitcast_tagged_to_word(Self::gasm(this), target),
        );
        // Update effect and control
        if !stack_slot.is_null() {
            *inputs.offset(c_arg_count.wrapping_add(1) as isize) = stack_slot;
            *inputs.offset(c_arg_count.wrapping_add(2) as isize) =
                GraphAssembler::effect(Self::gasm(this)).base.to_node_ptr();
            *inputs.offset(c_arg_count.wrapping_add(3) as isize) =
                GraphAssembler::control(Self::gasm(this)).base.to_node_ptr();
        } else {
            *inputs.offset(c_arg_count.wrapping_add(1) as isize) =
                GraphAssembler::effect(Self::gasm(this)).base.to_node_ptr();
            *inputs.offset(c_arg_count.wrapping_add(2) as isize) =
                GraphAssembler::control(Self::gasm(this)).base.to_node_ptr();
        }
        // Create the fast call
        let call = GraphAssembler::call_i32(Self::gasm(this), call_descriptor, inputs_size, inputs).to_node_ptr();
        // Reset the CPU profiler target address.
        GraphAssembler::store_i32(
            Self::gasm(this),
            StoreRepresentation::new(MachineType::PointerRepresentation(), WriteBarrierKind::NoWriteBarrier),
            target_address,
            0,
            GraphAssembler::int_ptr_constant(Self::gasm(this), 0),
        );
        call
    }

    pub unsafe fn propagate_exception(this: *mut Self) {
        let fun_id = FunctionId::PropagateException;
        let fun = Runtime::function_for_id(fun_id);
        let call_descriptor = Linkage::get_runtime_call_descriptor(
            TFGraph::zone(Self::graph(this)),
            fun_id,
            (*fun).nargs as i32,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            LazyDeoptOnThrow::new(false),
        );
        // The CEntryStub is loaded from the IsolateRoot so that generated code is
        // Isolate independent. At the moment this is only done for CEntryStub(1).
        let isolate_root = GraphAssembler::load_root_register(Self::gasm(this));
        let centry_id = builtin::WasmCEntry;
        let builtin_slot_offset = IsolateData::builtin_slot_offset(centry_id);
        let centry_stub =
            GraphAssembler::load_i32(Self::gasm(this), MachineType::Pointer(), isolate_root, builtin_slot_offset);
        rt::local!(inputs, [*mut Node; 6]);
        let mut count: i32 = 0;
        let v = count;
        count = v.wrapping_add(1);
        *(inputs as *mut *mut Node).offset(v as isize) = centry_stub;
        *(inputs as *mut *mut Node).offset({
            let v_2 = count;
            count = v_2.wrapping_add(1);
            v_2
        } as isize) =
            GraphAssembler::external_constant(Self::gasm(this), ExternalReference::create_function_id(fun_id));
        *(inputs as *mut *mut Node).offset({
            let v_2 = count;
            count = v_2.wrapping_add(1);
            v_2
        } as isize) = GraphAssembler::int32_constant(Self::gasm(this), (*fun).nargs as i32);
        *(inputs as *mut *mut Node).offset({
            let v_2 = count;
            count = v_2.wrapping_add(1);
            v_2
        } as isize) = GraphAssembler::int_ptr_constant(Self::gasm(this), 0);
        let v_2 = count;
        count = v_2.wrapping_add(1);
        *(inputs as *mut *mut Node).offset(v_2 as isize) = GraphAssembler::effect(Self::gasm(this)).base.to_node_ptr();
        let v_3 = count;
        count = v_3.wrapping_add(1);
        *(inputs as *mut *mut Node).offset(v_3 as isize) = GraphAssembler::control(Self::gasm(this)).base.to_node_ptr();
        GraphAssembler::call_i32(Self::gasm(this), call_descriptor, count, inputs as *mut *mut Node);
    }

    pub unsafe fn build(this: *mut Self, c_function: FastApiCallFunction, data_argument: *mut Node) -> *mut Node {
        let c_signature = c_function.signature;
        let c_arg_count = (*c_signature).argument_count() as i32;
        // Hint to fast path.
        rt::local!(GraphAssemblerLabel0, if_success = GraphAssembler::make_label(Self::gasm(this)));
        rt::local!(GraphAssemblerLabel0, if_error = GraphAssembler::make_deferred_label(Self::gasm(this)));
        // Generate fast call.

        let fast_target_address_input_index: i32 = 0;
        let fast_target_address_input_count: i32 = 1;
        let effect_and_control_input_count: i32 = 2;
        let extra_input_count = effect_and_control_input_count + if (*c_signature).has_options() { 1 } else { 0 };
        let inputs = Zone::allocate_array::<*mut Node>(
            TFGraph::zone(Self::graph(this)),
            fast_target_address_input_count.wrapping_add(c_arg_count).wrapping_add(extra_input_count) as usize,
        );
        let ref_type = ExternalReferenceType::FAST_C_CALL;
        // The inputs to {Call} node for the fast call look like:
        // [fast callee, receiver, ... C arguments, [optional Options], effect,
        //  control].
        //
        // The first input node represents the target address for the fast call.
        // If the function is not overloaded (c_functions.size() == 1) this is the
        // address associated to the first and only element in the c_functions vector.
        // If there are multiple overloads the value of this input will be set later
        // with a Phi node created by AdaptOverloadedFastCallArgument.
        *inputs.offset(fast_target_address_input_index as isize) = GraphAssembler::external_constant(
            Self::gasm(this),
            ExternalReference::create_usize(c_function.address, ref_type),
        );
        for i in 0..c_arg_count {
            *inputs.offset((i + fast_target_address_input_count) as isize) =
                function_4::<i32, *mut GraphAssemblerLabel0, *mut Node>::call_2((*this).get_parameter, i, if_error);
        }
        let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(
            TFGraph::zone(Self::graph(this)),
            1,
            c_arg_count.wrapping_add(if (*c_signature).has_options() { 1 } else { 0 }) as usize,
        );
        let return_type = MachineType::TypeForCType(*CFunctionInfo::return_info(c_signature));
        SignatureBuilder::<MachineSignature, MachineType>::add_return(&raw mut builder, return_type);
        for i in 0..c_arg_count {
            let type_ = *CFunctionInfo::argument_info(c_signature, i as u32);
            let machine_type = MachineType::TypeForCType(type_);
            SignatureBuilder::<MachineSignature, MachineType>::add_param(&raw mut builder, machine_type);
        }
        let mut stack_slot: *mut Node = std::ptr::null_mut::<Node>();
        if (*c_signature).has_options() {
            let align = align_of::<FastApiCallbackOptions>() as i32;
            let size = size_of::<FastApiCallbackOptions>() as i32;
            // If this check fails, you've probably added new fields to
            // v8::FastApiCallbackOptions, which means you'll need to write code
            // that initializes and reads from them too.
            stack_slot = GraphAssembler::stack_slot(Self::gasm(this), size, align, false).to_node_ptr();
            GraphAssembler::store_i32(
                Self::gasm(this),
                StoreRepresentation::new(MachineType::PointerRepresentation(), WriteBarrierKind::NoWriteBarrier),
                stack_slot,
                offset_of!(FastApiCallbackOptions, isolate) as i32,
                GraphAssembler::external_constant(Self::gasm(this), ExternalReference::isolate_address()),
            );
            let data_argument_to_pass = GraphAssembler::adapt_local_argument(Self::gasm(this), data_argument);
            let data_offset = offset_of!(FastApiCallbackOptions, data) as i32;
            GraphAssembler::store_i32(
                Self::gasm(this),
                StoreRepresentation::new(MachineType::PointerRepresentation(), WriteBarrierKind::NoWriteBarrier),
                stack_slot,
                data_offset,
                data_argument_to_pass,
            );
            function::<*const __policy_storage, *mut Node>::call_2((*this).initialize_options, stack_slot);
            SignatureBuilder::<MachineSignature, MachineType>::add_param(&raw mut builder, MachineType::Pointer()); // stack_slot
        }
        let call_descriptor = Linkage::get_simplified_c_descriptor(
            TFGraph::zone(Self::graph(this)),
            SignatureBuilder::<MachineSignature, MachineType>::get(&raw const builder),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        let c_call_result = Self::wrap_fast_call(
            this,
            call_descriptor,
            c_arg_count.wrapping_add(extra_input_count).wrapping_add(1),
            inputs,
            *inputs.add(0),
            c_signature,
            c_arg_count,
            stack_slot,
        );
        let exception = GraphAssembler::load_i32(
            Self::gasm(this),
            MachineType::IntPtr(),
            GraphAssembler::isolate_field(Self::gasm(this), IsolateFieldId::Exception),
            0,
        );
        let the_hole = GraphAssembler::load_i32(
            Self::gasm(this),
            MachineType::IntPtr(),
            GraphAssembler::load_root_register(Self::gasm(this)),
            IsolateData::root_slot_offset(RootIndex::TheHoleValue),
        );
        rt::local!(GraphAssemblerLabel0, throw_label = GraphAssembler::make_deferred_label(Self::gasm(this)));
        rt::local!(GraphAssemblerLabel0, done = GraphAssembler::make_label(Self::gasm(this)));
        GraphAssembler::goto_if_not_node(
            Self::gasm(this),
            GraphAssembler::int_ptr_equal(Self::gasm(this), exception, the_hole),
            throw_label,
        );
        GraphAssembler::goto_graph_assembler_label(Self::gasm(this), done);
        GraphAssembler::bind::<0, array_0_2<*mut Node>, array_0<MachineRepresentation, 1>>(
            Self::gasm(this),
            throw_label,
        );
        Self::propagate_exception(this);
        GraphAssembler::unreachable(Self::gasm(this));
        GraphAssembler::bind::<0, array_0_2<*mut Node>, array_0<MachineRepresentation, 1>>(Self::gasm(this), done);
        let fast_call_result = function_4::<*const CFunctionInfo, *mut Node, *mut Node>::call_2(
            (*this).convert_return_value,
            c_signature,
            c_call_result,
        );
        let mut merge = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut merge,
            Self::gasm(this),
            MachineRepresentation::Tagged,
        );
        GraphAssembler::goto_graph_assembler_label(Self::gasm(this), if_success);
        // We need to generate a fallback (both fast and slow call) in case
        // the generated code might fail, in case e.g. a Smi was passed where
        // a JSObject was expected and an error must be thrown
        if GraphAssemblerLabel0::is_used(if_error) {
            // Generate direct slow call.
            GraphAssembler::bind::<0, array_0_2<*mut Node>, array_0<MachineRepresentation, 1>>(
                Self::gasm(this),
                if_error,
            );
            let slow_call_result = function_2::<*mut Node>::call((*this).generate_slow_api_call);
            GraphAssembler::goto::<*mut Node>(Self::gasm(this), &raw mut merge, slow_call_result);
        }
        GraphAssembler::bind::<0, array_0_2<*mut Node>, array_0<MachineRepresentation, 1>>(
            Self::gasm(this),
            if_success,
        );
        GraphAssembler::goto::<*mut Node>(Self::gasm(this), &raw mut merge, fast_call_result);
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            Self::gasm(this),
            &raw mut merge,
        );
        <GraphAssemblerLabel<1>>::phi_at(&raw mut merge, 0)
    }
}

pub unsafe fn build_fast_api_call(
    isolate: *mut Isolate,
    graph: *mut TFGraph,
    graph_assembler: *mut GraphAssembler,
    c_function: FastApiCallFunction,
    data_argument: *mut Node,
    get_parameter: *const function_4<i32, *mut GraphAssemblerLabel0, *mut Node>,
    convert_return_value: *const function_4<*const CFunctionInfo, *mut Node, *mut Node>,
    initialize_options: *const function<*const __policy_storage, *mut Node>,
    generate_slow_api_call: *const function_2<*mut Node>,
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
    FastApiCallBuilder::build(&raw mut builder, c_function, data_argument)
}

pub unsafe fn get_fast_api_call_target(
    broker: *mut JSHeapBroker,
    function_template_info: FunctionTemplateInfoRef,
    arg_count: usize,
) -> FastApiCallFunction {
    if !V8_FLAGS.turbo_fast_api_calls.to_bool() {
        return FastApiCallFunction { address: 0, signature: std::ptr::null::<CFunctionInfo>() };
    }
    rt::local!(
        ZoneVector<CFunctionInfoWithDetails>,
        overloads = FunctionTemplateInfoRef::c_functions_with_signatures(&raw const function_template_info, broker)
    );
    let overloads_count = ZoneVector::<CFunctionInfoWithDetails>::size(overloads);
    // Only considers entries whose type list length matches arg_count.
    for i in 0..overloads_count {
        let c_signature = (*ZoneVector::<CFunctionInfoWithDetails>::index(overloads, i)).signature;
        let len = (*c_signature).argument_count().wrapping_sub(GET_FAST_API_CALL_TARGET_RECEIVER as u32) as usize;
        let optimize_to_fast_call = len == arg_count && can_optimize_fast_signature(c_signature);
        if optimize_to_fast_call {
            return FastApiCallFunction {
                address: (*ZoneVector::<CFunctionInfoWithDetails>::index(overloads, i)).address,
                signature: c_signature,
            };
        }
    }
    FastApiCallFunction { address: 0, signature: std::ptr::null::<CFunctionInfo>() }
}

pub const GET_FAST_API_CALL_TARGET_RECEIVER: i32 = 1;
