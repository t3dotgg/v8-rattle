// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/fast-api-calls.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::{
    CFunctionInfo, CTypeInfoType, FastApiCallbackOptions, c_type_info_flags, c_type_info_type,
};
use crate::lib::functional::{__policy_storage, function, function_3, function_4};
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
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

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

pub unsafe fn can_optimize_fast_signature(c_signature: Ptr<CFunctionInfo>) -> bool {
    let mut i: u32 = 0;
    while i < c_signature.argument_count() {
        // Clamp lowering in FastApiCallLoweringReducer uses rounding.
        let flags = c_signature.argument_info(i).get_flags();
        if (flags & c_type_info_flags::CLAMP_BIT) != 0 {
            return CpuFeatures::is_supported(CpuFeature::SSE4_2);
        }
        i = i.wrapping_add(1);
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallBuilder {
    pub isolate: Ptr<Isolate>,
    pub graph: Ptr<TFGraph>,
    pub graph_assembler: Ptr<GraphAssembler>,
    pub get_parameter: Ptr<function_4<i32, *mut GraphAssemblerLabel0, *mut Node>>,
    pub convert_return_value: Ptr<function_4<*const CFunctionInfo, *mut Node, *mut Node>>,
    pub initialize_options: Ptr<function<*const __policy_storage, *mut Node>>,
    pub generate_slow_api_call: Ptr<function_3<*mut Node>>,
}

impl FastApiCallBuilder {
    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        graph: Ptr<TFGraph>,
        graph_assembler: Ptr<GraphAssembler>,
        get_parameter: Ptr<function_4<i32, *mut GraphAssemblerLabel0, *mut Node>>,
        convert_return_value: Ptr<function_4<*const CFunctionInfo, *mut Node, *mut Node>>,
        initialize_options: Ptr<function<*const __policy_storage, *mut Node>>,
        generate_slow_api_call: Ptr<function_3<*mut Node>>,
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
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.graph }

    #[inline]
    pub unsafe fn gasm(&self) -> Ptr<GraphAssembler> { self.graph_assembler }

    pub unsafe fn wrap_fast_call(
        &self,
        call_descriptor: Ptr<CallDescriptor>,
        inputs_size: i32,
        inputs: Ptr<Ptr<Node>>,
        target: Ptr<Node>,
        c_signature: Ptr<CFunctionInfo>,
        c_arg_count: i32,
        stack_slot: Ptr<Node>,
    ) -> Ptr<Node> {
        // CPU profiler support
        let target_address = self.gasm().isolate_field(IsolateFieldId::FastApiCallTarget);
        self.gasm().store_i32(
            StoreRepresentation::new(MachineType::PointerRepresentation(), WriteBarrierKind::NoWriteBarrier),
            target_address,
            0,
            self.gasm().bitcast_tagged_to_word(target),
        );
        // Update effect and control
        if !stack_slot.is_null() {
            *inputs.offset(c_arg_count.wrapping_add(1) as isize).m() = stack_slot;
            *inputs.offset(c_arg_count.wrapping_add(2) as isize).m() = self.gasm().effect().to_node_ptr();
            *inputs.offset(c_arg_count.wrapping_add(3) as isize).m() = self.gasm().control().to_node_ptr();
        } else {
            *inputs.offset(c_arg_count.wrapping_add(1) as isize).m() = self.gasm().effect().to_node_ptr();
            *inputs.offset(c_arg_count.wrapping_add(2) as isize).m() = self.gasm().control().to_node_ptr();
        }
        // Create the fast call
        let call = self.gasm().call_i32(call_descriptor, inputs_size, inputs).to_node_ptr();
        // Reset the CPU profiler target address.
        self.gasm().store_i32(
            StoreRepresentation::new(MachineType::PointerRepresentation(), WriteBarrierKind::NoWriteBarrier),
            target_address,
            0,
            self.gasm().int_ptr_constant(0),
        );
        call
    }

    pub unsafe fn propagate_exception(&self) {
        let fun_id = FunctionId::PropagateException;
        let fun = Runtime::function_for_id(fun_id);
        let call_descriptor = Linkage::get_runtime_call_descriptor(
            self.graph().zone(),
            fun_id,
            fun.nargs as i32,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            LazyDeoptOnThrow::new(false),
        );
        // The CEntryStub is loaded from the IsolateRoot so that generated code is
        // Isolate independent. At the moment this is only done for CEntryStub(1).
        let isolate_root = self.gasm().load_root_register();
        rt::dcheck!(1 == fun.result_size);
        let centry_id = builtin::WasmCEntry;
        let builtin_slot_offset = IsolateData::builtin_slot_offset(centry_id);
        let centry_stub = self.gasm().load_i32(MachineType::Pointer(), isolate_root, builtin_slot_offset);
        rt::local!(inputs, [Ptr<Node>; 6]);
        let mut count: i32 = 0;
        let v = count;
        count = v.wrapping_add(1);
        *inputs.cast::<Ptr<Node>>().offset(v as isize).m() = centry_stub;
        *inputs
            .cast::<Ptr<Node>>()
            .offset({
                let v_2 = count;
                count = v_2.wrapping_add(1);
                v_2
            } as isize)
            .m() = self.gasm().external_constant(ExternalReference::create_function_id(fun_id));
        *inputs
            .cast::<Ptr<Node>>()
            .offset({
                let v_2 = count;
                count = v_2.wrapping_add(1);
                v_2
            } as isize)
            .m() = self.gasm().int32_constant(fun.nargs as i32);
        *inputs
            .cast::<Ptr<Node>>()
            .offset({
                let v_2 = count;
                count = v_2.wrapping_add(1);
                v_2
            } as isize)
            .m() = self.gasm().int_ptr_constant(0);
        let v_2 = count;
        count = v_2.wrapping_add(1);
        *inputs.cast::<Ptr<Node>>().offset(v_2 as isize).m() = self.gasm().effect().to_node_ptr();
        let v_3 = count;
        count = v_3.wrapping_add(1);
        *inputs.cast::<Ptr<Node>>().offset(v_3 as isize).m() = self.gasm().control().to_node_ptr();
        rt::dcheck!(6 == count);
        self.gasm().call_i32(call_descriptor, count, inputs.cast());
    }

    pub unsafe fn build(&self, c_function: FastApiCallFunction, data_argument: Ptr<Node>) -> Ptr<Node> {
        let c_signature = c_function.signature;
        let c_arg_count = c_signature.argument_count() as i32;
        // Hint to fast path.
        rt::local!(GraphAssemblerLabel0, if_success = self.gasm().make_label());
        rt::local!(GraphAssemblerLabel0, if_error = self.gasm().make_deferred_label());
        // Generate fast call.

        let fast_target_address_input_index: i32 = 0;
        let fast_target_address_input_count: i32 = 1;
        let effect_and_control_input_count: i32 = 2;
        let extra_input_count = effect_and_control_input_count + if c_signature.has_options() { 1 } else { 0 };
        let inputs = self.graph().zone().allocate_array::<Ptr<Node>>(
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
        *inputs.offset(fast_target_address_input_index as isize).m() =
            self.gasm().external_constant(ExternalReference::create_usize(c_function.address, ref_type));
        for i in 0..c_arg_count {
            *inputs.offset((i + fast_target_address_input_count) as isize).m() = self.get_parameter.call(i, if_error);
        }
        rt::dcheck!(!(*inputs.offset(fast_target_address_input_index as isize)).is_null());
        let builder = SignatureBuilder::<MachineSignature, MachineType>::new(
            self.graph().zone(),
            1,
            c_arg_count.wrapping_add(if c_signature.has_options() { 1 } else { 0 }) as usize,
        );
        let return_type = MachineType::TypeForCType(*c_signature.return_info());
        builder.add_return(return_type);
        for i in 0..c_arg_count {
            let type_ = *c_signature.argument_info(i as u32);
            let machine_type = MachineType::TypeForCType(type_);
            builder.add_param(machine_type);
        }
        let mut stack_slot: Ptr<Node> = Ptr::null();
        if c_signature.has_options() {
            let align = align_of::<FastApiCallbackOptions>() as i32;
            let size = size_of::<FastApiCallbackOptions>() as i32;
            // If this check fails, you've probably added new fields to
            // v8::FastApiCallbackOptions, which means you'll need to write code
            // that initializes and reads from them too.
            stack_slot = self.gasm().stack_slot(size, align, false).to_node_ptr();
            self.gasm().store_i32(
                StoreRepresentation::new(MachineType::PointerRepresentation(), WriteBarrierKind::NoWriteBarrier),
                stack_slot,
                offset_of!(FastApiCallbackOptions, isolate) as i32,
                self.gasm().external_constant(ExternalReference::isolate_address()),
            );
            let data_argument_to_pass = self.gasm().adapt_local_argument(data_argument);
            let data_offset = offset_of!(FastApiCallbackOptions, data) as i32;
            self.gasm().store_i32(
                StoreRepresentation::new(MachineType::PointerRepresentation(), WriteBarrierKind::NoWriteBarrier),
                stack_slot,
                data_offset,
                data_argument_to_pass,
            );
            self.initialize_options.call(stack_slot);
            builder.add_param(MachineType::Pointer()); // stack_slot
        }
        let call_descriptor = Linkage::get_simplified_c_descriptor(
            self.graph().zone(),
            builder.get(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        let c_call_result = self.wrap_fast_call(
            call_descriptor,
            c_arg_count.wrapping_add(extra_input_count).wrapping_add(1),
            inputs,
            *inputs.add(0),
            c_signature,
            c_arg_count,
            stack_slot,
        );
        let exception =
            self.gasm().load_i32(MachineType::IntPtr(), self.gasm().isolate_field(IsolateFieldId::Exception), 0);
        let the_hole = self.gasm().load_i32(
            MachineType::IntPtr(),
            self.gasm().load_root_register(),
            IsolateData::root_slot_offset(RootIndex::TheHoleValue),
        );
        rt::local!(GraphAssemblerLabel0, throw_label = self.gasm().make_deferred_label());
        rt::local!(GraphAssemblerLabel0, done = self.gasm().make_label());
        self.gasm().goto_if_not_node(self.gasm().int_ptr_equal(exception, the_hole), throw_label);
        self.gasm().goto_graph_assembler_label(done);
        self.gasm().bind_0(throw_label);
        self.propagate_exception();
        self.gasm().unreachable();
        self.gasm().bind_0(done);
        let fast_call_result = self.convert_return_value.call(c_signature, c_call_result);
        rt::local!(GraphAssemblerLabel<1>, mut merge = self.gasm().make_label_with_rep(MachineRepresentation::Tagged));
        self.gasm().goto_graph_assembler_label(if_success);
        // We need to generate a fallback (both fast and slow call) in case
        // the generated code might fail, in case e.g. a Smi was passed where
        // a JSObject was expected and an error must be thrown
        if if_error.is_used() {
            // Generate direct slow call.
            self.gasm().bind_0(if_error);
            let slow_call_result = self.generate_slow_api_call.call_2();
            self.gasm().goto(merge.p(), slow_call_result);
        }
        self.gasm().bind_0(if_success);
        self.gasm().goto(merge.p(), fast_call_result);
        self.gasm().bind(merge.p());
        merge.phi_at(0)
    }
}

pub unsafe fn build_fast_api_call(
    isolate: Ptr<Isolate>,
    graph: Ptr<TFGraph>,
    graph_assembler: Ptr<GraphAssembler>,
    c_function: FastApiCallFunction,
    data_argument: Ptr<Node>,
    get_parameter: Ptr<function_4<i32, *mut GraphAssemblerLabel0, *mut Node>>,
    convert_return_value: Ptr<function_4<*const CFunctionInfo, *mut Node, *mut Node>>,
    initialize_options: Ptr<function<*const __policy_storage, *mut Node>>,
    generate_slow_api_call: Ptr<function_3<*mut Node>>,
) -> Ptr<Node> {
    let builder = FastApiCallBuilder::new(
        isolate,
        graph,
        graph_assembler,
        get_parameter,
        convert_return_value,
        initialize_options,
        generate_slow_api_call,
    );
    builder.build(c_function, data_argument)
}

pub unsafe fn get_fast_api_call_target(
    broker: Ptr<JSHeapBroker>,
    function_template_info: FunctionTemplateInfoRef,
    arg_count: usize,
) -> FastApiCallFunction {
    if !V8_FLAGS.turbo_fast_api_calls.to_value() {
        return FastApiCallFunction { address: 0, signature: Ptr::null() };
    }
    rt::local!(
        ZoneVector<CFunctionInfoWithDetails>,
        overloads = function_template_info.c_functions_with_signatures(broker)
    );
    let overloads_count = overloads.size();
    // Only considers entries whose type list length matches arg_count.
    for i in 0..overloads_count {
        let c_signature = overloads.index(i).signature;
        let len = c_signature.argument_count().wrapping_sub(GET_FAST_API_CALL_TARGET_RECEIVER as u32) as usize;
        let optimize_to_fast_call = len == arg_count && can_optimize_fast_signature(c_signature);
        if optimize_to_fast_call {
            return FastApiCallFunction { address: overloads.index(i).address, signature: c_signature };
        }
    }
    FastApiCallFunction { address: 0, signature: Ptr::null() }
}

pub const GET_FAST_API_CALL_TARGET_RECEIVER: i32 = 1;
