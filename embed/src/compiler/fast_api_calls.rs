// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/fast-api-calls.cc
// What libv8.so has in another form than src/compiler/fast_api_calls.rs, or alone.

use super::*;
use crate::lib::functional::{__policy_func, function_24, function_25};
use crate::src::base::logging::unreachable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallBuilder {
    pub isolate: *mut Isolate,
    pub graph: *mut TFGraph,
    pub graph_assembler: *mut GraphAssembler,
    pub get_parameter: *const function_25,
    pub convert_return_value: *const function_24,
    pub initialize_options: *const function<__policy_func<unsafe fn(*const __policy_storage, *mut Node)>>,
    pub generate_slow_api_call: *const function_2<__policy_func<unsafe fn(*const __policy_storage) -> *mut Node>>,
}

impl FastApiCallBuilder {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        graph: *mut TFGraph,
        graph_assembler: *mut GraphAssembler,
        get_parameter: *const function_25,
        convert_return_value: *const function_24,
        initialize_options: *const function<__policy_func<unsafe fn(*const __policy_storage, *mut Node)>>,
        generate_slow_api_call: *const function_2<__policy_func<unsafe fn(*const __policy_storage) -> *mut Node>>,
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
                function_25::call_2((*this).get_parameter, i, if_error);
        }
        let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(
            TFGraph::zone(Self::graph(this)),
            1,
            c_arg_count.wrapping_add(if (*c_signature).has_options() { 1 } else { 0 }) as usize,
        );
        let return_type = MachineType::TypeForCType(*CFunctionInfo::return_info(c_signature));
        SignatureBuilder::add_return(&raw mut builder, return_type);
        for i in 0..c_arg_count {
            let type_ = *CFunctionInfo::argument_info(c_signature, i as u32);
            let machine_type = MachineType::TypeForCType(type_);
            SignatureBuilder::add_param(&raw mut builder, machine_type);
        }
        let mut stack_slot: *mut Node = ptr::null_mut();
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
            function::call_2((*this).initialize_options, stack_slot);
            SignatureBuilder::add_param(&raw mut builder, MachineType::Pointer()); // stack_slot
        }
        let call_descriptor = Linkage::get_simplified_c_descriptor(
            TFGraph::zone(Self::graph(this)),
            SignatureBuilder::get(&raw const builder),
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
        GraphAssembler::bind(Self::gasm(this), throw_label);
        Self::propagate_exception(this);
        GraphAssembler::unreachable(Self::gasm(this));
        GraphAssembler::bind(Self::gasm(this), done);
        let fast_call_result = function_24::call_2((*this).convert_return_value, c_signature, c_call_result);
        let mut merge = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_with_rep(&raw mut merge, Self::gasm(this), MachineRepresentation::Tagged);
        GraphAssembler::goto_graph_assembler_label(Self::gasm(this), if_success);
        // We need to generate a fallback (both fast and slow call) in case
        // the generated code might fail, in case e.g. a Smi was passed where
        // a JSObject was expected and an error must be thrown
        if GraphAssemblerLabel0::is_used(if_error) {
            // Generate direct slow call.
            GraphAssembler::bind(Self::gasm(this), if_error);
            let slow_call_result = function_2::call::<*mut Node>((*this).generate_slow_api_call);
            GraphAssembler::goto(Self::gasm(this), &raw mut merge, slow_call_result);
        }
        GraphAssembler::bind(Self::gasm(this), if_success);
        GraphAssembler::goto(Self::gasm(this), &raw mut merge, fast_call_result);
        GraphAssembler::bind(Self::gasm(this), &raw mut merge);
        GraphAssemblerLabel::phi_at(&raw mut merge, 0)
    }
}

pub unsafe fn build_fast_api_call(
    isolate: *mut Isolate,
    graph: *mut TFGraph,
    graph_assembler: *mut GraphAssembler,
    c_function: FastApiCallFunction,
    data_argument: *mut Node,
    get_parameter: *const function_25,
    convert_return_value: *const function_24,
    initialize_options: *const function<__policy_func<unsafe fn(*const __policy_storage, *mut Node)>>,
    generate_slow_api_call: *const function_2<__policy_func<unsafe fn(*const __policy_storage) -> *mut Node>>,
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
