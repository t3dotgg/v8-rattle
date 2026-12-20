// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-compiler.cc, src/compiler/wasm-compiler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::lib::memory::{UniquePtrArray_2, allocator, default_delete, unique_ptr};
use crate::lib::ostream::{ostream, shl, shl_2, shl_4};
use crate::lib::span::span;
use crate::lib::string::CharTraitsI8;
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, Validation};
use crate::src::base::vector::{Vector, array_vector, vector_of, vector_of_with_size};
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::compiler::{CompilationJobStatus, OptimizedCompilationJob};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::{FunctionSig, MachineSignature, Signature, SignatureBuilder};
use crate::src::common::globals::{BranchHint, MIN_PARAMETER_INDEX, WasmCodePointer};
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::diamond::Diamond;
use crate::src::compiler::graph_assembler::GraphAssembler;
use crate::src::compiler::int64_lowering::Int64Lowering;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turboshaft::wasm_turboshaft_compiler::TurboshaftCompilationJob;
use crate::src::compiler::wasm_compiler_definitions::{WasmCallKind, get_wasm_call_descriptor};
use crate::src::compiler::wasm_graph_assembler::WasmGraphAssembler;
use crate::src::compiler::wasm_inlining_into_js::WasmIntoJSInliner;
use crate::src::copies::base::logging::cmp_ne_impl_compilation_job_status;
use crate::src::copies::base::small_vector::{INLINE_SIZE_1, INLINE_SIZE_16};
use crate::src::copies::lib::ostream::endl;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::counters::Counters;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::compilation_environment::{CompilationState, WireBytesStorage};
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_compiler::{ALREADY_VALIDATED, AssumptionsJournal, WasmCompilationResult};
use crate::src::wasm::module_instantiate::{DEFAULT_IMPORT_CALL_KIND, ImportCallKind, Suspend, WrapperCompilationInfo};
use crate::src::wasm::value_type::{CanonicalSig, CanonicalValueType, ValueKind, WASM_I64};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::{WasmFunction, print_signature};
use crate::src::wasm::wasm_objects::WasmExportedFunction;
use crate::src::wasm::wasm_opcodes::is_js_compatible_signature;
use crate::src::zone::zone::Zone;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallOrigin {
    CalledFromWasm,
    CalledFromJS,
}

/// c_entry_fp
pub static C_WASM_ENTRY_SIG_TYPES: rt::Const<[MachineType; 5]> = rt::Const::new([
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::None },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Tagged, semantic: MachineSemantic::Any },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::None },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::None },
]);

pub static C_WASM_ENTRY_SIG: rt::Const<MachineSignature> = rt::Const::new(MachineSignature {
    return_count: 1,
    parameter_count: 4,
    reps: C_WASM_ENTRY_SIG_TYPES.p() as *const MachineType,
});

#[inline]
pub unsafe fn c_wasm_entry_signature() -> *const MachineSignature { C_WASM_ENTRY_SIG.p() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationData {
    pub func_body: *const FunctionBody,
    pub wire_bytes_storage: *const WireBytesStorage,
    pub node_origins: *mut NodeOriginTable,
    pub assumptions: unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>,
    pub source_positions: *mut SourcePositionTable,
    pub func_index: i32,
    pub validate_callees: Validation,
}

impl WasmCompilationData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<AssumptionsJournal, default_delete<AssumptionsJournal>>::destroy_2::<()>(
            &raw mut (*this).assumptions,
        );
    }

    #[inline]
    pub unsafe fn new(func_body: *const FunctionBody) -> Self {
        Self {
            func_body,
            wire_bytes_storage: std::ptr::null::<WireBytesStorage>(),
            node_origins: std::ptr::null_mut::<NodeOriginTable>(),
            assumptions: unique_ptr::<AssumptionsJournal, default_delete<AssumptionsJournal>>::new(),
            source_positions: std::ptr::null_mut::<SourcePositionTable>(),
            func_index: 0,
            validate_callees: ALREADY_VALIDATED,
        }
    }

    #[inline]
    pub unsafe fn body_size(this: *mut Self) -> usize {
        rt::ptr_diff((*(*this).func_body).end, (*(*this).func_body).start) as usize
    }
}

impl rt::Destroy for WasmCompilationData {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCompilationData) { WasmCompilationData::destroy(this) }
}

pub unsafe fn contains_int64(sig: *const CanonicalSig) -> bool {
    let range = Signature::<CanonicalValueType>::all(sig as *const Signature<CanonicalValueType>);
    for type_ in rt::values(range.begin(), range.end()) {
        if WASM_I64.eq_canonical_value_type(type_) {
            return true;
        }
    }
    false
}

pub unsafe fn try_wasm_inlining(
    fct_index: i32,
    native_module: *mut NativeModule,
    inlining_id: i32,
    mcgraph: *mut MachineGraph,
    spt: *mut SourcePositionTable,
) -> bool {
    let module = NativeModule::module(native_module);
    let inlinee =
        vector::<WasmFunction, allocator<WasmFunction>>::index(&raw const (*module).functions, fct_index as usize);
    // TODO(mliedtke): What would be a proper maximum size?
    let max_wasm_inlinee_size: u32 = 30;
    if (*inlinee).code.length() > max_wasm_inlinee_size {
        if V8_FLAGS.trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl::<StdoutStream, 2>(
                    shl::<StdoutStream, 2>(
                        shl_2::<StdoutStream, u32>(
                            shl::<StdoutStream, 4>(
                                shl_2::<StdoutStream, u32>(
                                    shl::<StdoutStream, 64>(
                                        t.live(),
                                        rt::literal(
                                            b"- not inlining: function body is larger than max inlinee size (\0",
                                        ),
                                    ),
                                    (*inlinee).code.length(),
                                ),
                                rt::literal(b" > \0"),
                            ),
                            max_wasm_inlinee_size,
                        ),
                        rt::literal(b")\0"),
                    ),
                    rt::literal(b"\n\0"),
                );
            }
        }
        return false;
    }
    if (*inlinee).imported {
        if V8_FLAGS.trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl::<StdoutStream, 2>(
                    shl::<StdoutStream, 37>(t.live(), rt::literal(b"- not inlining: function is imported\0")),
                    rt::literal(b"\n\0"),
                );
            }
        }
        return false;
    }
    if CompilationState::detected_features(NativeModule::compilation_state(native_module)).has_shared() {
        // The Turbofan Wasm code has not been updated to support the experimental
        // shared-everything feature. It is unlikely that it will become
        // non-experimental any time soon while we plan to remove the Turbofan code
        // soon.
        if V8_FLAGS.trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl::<StdoutStream, 2>(
                    shl::<StdoutStream, 58>(
                        t.live(),
                        rt::literal(b"- not inlining: module uses experimental 'shared' feature\0"),
                    ),
                    rt::literal(b"\n\0"),
                );
            }
        }
        return false;
    }
    let bytes = NativeModule::wire_bytes(native_module)
        .sub_vector((*inlinee).code.offset() as usize, (*inlinee).code.end_offset() as usize);
    let inlinee_body = FunctionBody::new((*inlinee).sig, (*inlinee).code.offset(), bytes.begin(), bytes.end());
    let result = WasmIntoJSInliner::try_inlining(
        TFGraph::zone(MachineGraph::graph(mcgraph)),
        module,
        mcgraph,
        &raw const inlinee_body,
        bytes,
        spt,
        inlining_id,
    );
    if V8_FLAGS.trace_turbo_inlining.to_bool() {
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            shl::<StdoutStream, 2>(
                shl_4::<StdoutStream, *const i8, CharTraitsI8>(
                    t.live(),
                    if result {
                        c"- inlining Wasm function".as_ptr()
                    } else {
                        c"- not inlining: function body contains unsupported instructions".as_ptr()
                    },
                ),
                rt::literal(b"\n\0"),
            );
        }
    }
    result
}

pub unsafe fn create_machine_signature_canonical_value_type(
    zone: *mut Zone,
    sig: *const Signature<CanonicalValueType>,
    origin: CallOrigin,
) -> *mut Signature<MachineRepresentation> {
    let mut builder =
        SignatureBuilder::<Signature<MachineRepresentation>, MachineRepresentation>::new_machine_representation(
            zone,
            Signature::<CanonicalValueType>::return_count(sig),
            Signature::<CanonicalValueType>::parameter_count(sig),
        );
    let range = Signature::<CanonicalValueType>::returns(sig);
    for ret_ in rt::values(range.begin(), range.end()) {
        if matches!(origin, CallOrigin::CalledFromJS) {
            SignatureBuilder::<Signature<MachineRepresentation>, MachineRepresentation>::add_return(
                &raw mut builder,
                MachineRepresentation::Tagged,
            );
        } else {
            SignatureBuilder::<Signature<MachineRepresentation>, MachineRepresentation>::add_return(
                &raw mut builder,
                ret_.base.machine_representation(),
            );
        }
    }
    let range_2 = Signature::<CanonicalValueType>::parameters(sig);
    for param in rt::values(range_2.begin(), range_2.end()) {
        if matches!(origin, CallOrigin::CalledFromJS) {
            // Parameters coming from JavaScript are always tagged values. Especially
            // when the signature says that it's an I64 value, then a BigInt object is
            // provided by JavaScript, and not two 32-bit parameters.
            SignatureBuilder::<Signature<MachineRepresentation>, MachineRepresentation>::add_param(
                &raw mut builder,
                MachineRepresentation::Tagged,
            );
        } else {
            SignatureBuilder::<Signature<MachineRepresentation>, MachineRepresentation>::add_param(
                &raw mut builder,
                param.base.machine_representation(),
            );
        }
    }
    SignatureBuilder::<Signature<MachineRepresentation>, MachineRepresentation>::get(&raw const builder)
}

pub unsafe fn create_machine_signature_value_type(
    zone: *mut Zone,
    sig: *const FunctionSig,
    origin: CallOrigin,
) -> *mut Signature<MachineRepresentation> {
    let mut builder =
        SignatureBuilder::<Signature<MachineRepresentation>, MachineRepresentation>::new_machine_representation(
            zone,
            FunctionSig::return_count(sig),
            FunctionSig::parameter_count(sig),
        );
    let range = FunctionSig::returns(sig);
    for ret_ in rt::values(range.begin(), range.end()) {
        if matches!(origin, CallOrigin::CalledFromJS) {
            SignatureBuilder::<Signature<MachineRepresentation>, MachineRepresentation>::add_return(
                &raw mut builder,
                MachineRepresentation::Tagged,
            );
        } else {
            SignatureBuilder::<Signature<MachineRepresentation>, MachineRepresentation>::add_return(
                &raw mut builder,
                ret_.base.machine_representation(),
            );
        }
    }
    let range_2 = FunctionSig::parameters(sig);
    for param in rt::values(range_2.begin(), range_2.end()) {
        if matches!(origin, CallOrigin::CalledFromJS) {
            // Parameters coming from JavaScript are always tagged values. Especially
            // when the signature says that it's an I64 value, then a BigInt object is
            // provided by JavaScript, and not two 32-bit parameters.
            SignatureBuilder::<Signature<MachineRepresentation>, MachineRepresentation>::add_param(
                &raw mut builder,
                MachineRepresentation::Tagged,
            );
        } else {
            SignatureBuilder::<Signature<MachineRepresentation>, MachineRepresentation>::add_param(
                &raw mut builder,
                param.base.machine_representation(),
            );
        }
    }
    SignatureBuilder::<Signature<MachineRepresentation>, MachineRepresentation>::get(&raw const builder)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperGraphBuilder {
    pub gasm: WasmGraphAssembler,
    pub zone: *mut Zone,
    pub mcgraph: *mut MachineGraph,
    pub parameters: *mut *mut Node,
    pub wrapper_sig: *const CanonicalSig,
    pub isolate: *mut Isolate,
}

impl WasmWrapperGraphBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmGraphAssembler::destroy(&raw mut (*this).gasm); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        mcgraph: *mut MachineGraph,
        wrapper_sig: *const CanonicalSig,
        isolate: *mut Isolate,
    ) {
        WasmGraphAssembler::construct(&raw mut (*this).gasm, mcgraph, zone);
        (*this).zone = zone;
        (*this).mcgraph = mcgraph;
        (*this).parameters = std::ptr::null_mut::<*mut Node>();
        (*this).wrapper_sig = wrapper_sig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn start(this: *mut Self, params: u32) {
        let start = TFGraph::new_node_2(
            Self::graph(this),
            CommonOperatorBuilder::start(MachineGraph::common((*this).mcgraph), params as i32),
        );
        TFGraph::set_start(Self::graph(this), start);
        Self::set_effect_control(this, start);
        // Initialize parameter nodes.
        (*this).parameters = Zone::allocate_array::<*mut Node>((*this).zone, params as usize);
        for i in 0..params {
            *(*this).parameters.offset(i as isize) = std::ptr::null_mut::<Node>();
        }
        // Initialize closure check.
        let param = Self::param(this, Linkage::JS_CALL_CLOSURE_PARAM_INDEX, c"%closure".as_ptr());
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::assert(
                this,
                WasmGraphAssembler::has_instance_type_in_range(
                    &raw mut (*this).gasm,
                    param,
                    instance_types::FIRST_JS_FUNCTION_TYPE,
                    instance_types::LAST_JS_FUNCTION_TYPE,
                ),
                AbortReason::UnexpectedInstanceType,
            );
        }
        TFGraph::set_end(
            Self::graph(this),
            TFGraph::new_node_2(
                Self::graph(this),
                CommonOperatorBuilder::end(MachineGraph::common((*this).mcgraph), 0),
            ),
        );
    }

    #[inline]
    pub unsafe fn param(this: *mut Self, index: i32, debug_name: *const i8) -> *mut Node {
        // Turbofan allows negative parameter indices.
        let array_index = index.wrapping_sub(MIN_PARAMETER_INDEX);
        if (*(*this).parameters.offset(array_index as isize)).is_null() {
            *(*this).parameters.offset(array_index as isize) = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::parameter(MachineGraph::common((*this).mcgraph), index, debug_name),
                TFGraph::start(Self::graph(this)),
            );
        }
        *(*this).parameters.offset(array_index as isize)
    }

    #[inline]
    pub unsafe fn terminate_throw(this: *mut Self, effect: *mut Node, control: *mut Node) {
        let terminate = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::throw(MachineGraph::common((*this).mcgraph)),
            effect,
            control,
        );
        WasmGraphAssembler::merge_control_to_end(&raw mut (*this).gasm, terminate);
        GraphAssembler::initialize_effect_control(
            &raw mut (*this).gasm.base,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
    }

    #[inline]
    pub unsafe fn no_context_constant(this: *mut Self) -> *mut Node {
        MachineGraph::int_ptr_constant((*this).mcgraph, 0)
    }

    #[inline]
    pub unsafe fn build_load_isolate_root(this: *mut Self) -> *mut Node {
        MachineGraph::int_ptr_constant((*this).mcgraph, Isolate::isolate_root((*this).isolate) as isize)
    }

    #[inline]
    pub unsafe fn int32_constant(this: *mut Self, value: i32) -> *mut Node {
        MachineGraph::int32_constant((*this).mcgraph, value)
    }

    #[inline]
    pub unsafe fn undefined_value(this: *mut Self) -> *mut Node {
        TFGraph::new_node_2(
            Self::graph(this),
            CommonOperatorBuilder::heap_constant(
                MachineGraph::common((*this).mcgraph),
                &Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                )),
            ),
        )
    }

    #[inline]
    pub unsafe fn return_(this: *mut Self, val: *mut Node) -> *mut Node {
        let mut buf: [*mut Node; 4] = [Self::int32_constant(this, 0), val, Self::effect(this), Self::control(this)];
        let ret_ = TFGraph::new_node_with_input_count(
            Self::graph(this),
            CommonOperatorBuilder::return_(MachineGraph::common((*this).mcgraph), 1),
            4,
            &raw mut buf as *const *mut Node,
            false,
        );
        WasmGraphAssembler::merge_control_to_end(&raw mut (*this).gasm, ret_);
        ret_
    }

    #[inline]
    pub unsafe fn effect(this: *mut Self) -> *mut Node {
        GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr()
    }

    #[inline]
    pub unsafe fn control(this: *mut Self) -> *mut Node {
        GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr()
    }

    #[inline]
    pub unsafe fn set_effect(this: *mut Self, node: *mut Node) -> *mut Node {
        Self::set_effect_control_with_control(this, node, Self::control(this));
        node
    }

    #[inline]
    pub unsafe fn set_control(this: *mut Self, node: *mut Node) -> *mut Node {
        Self::set_effect_control_with_control(this, Self::effect(this), node);
        node
    }

    #[inline]
    pub unsafe fn set_effect_control_with_control(this: *mut Self, effect: *mut Node, control: *mut Node) {
        GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect, control);
    }

    #[inline]
    pub unsafe fn set_effect_control(this: *mut Self, effect_and_control: *mut Node) -> *mut Node {
        Self::set_effect_control_with_control(this, effect_and_control, effect_and_control);
        effect_and_control
    }

    #[inline]
    pub unsafe fn build_call_node(
        this: *mut Self,
        param_count: usize,
        args: Vector<*mut Node>,
        implicit_first_arg: *mut Node,
        op: *const Operator,
        frame_state: *mut Node,
    ) -> *mut Node {
        let has_frame_state = if !frame_state.is_null() { 1i32 } else { 0i32 } as usize;
        let extra: usize = 3; // instance_node, effect, and control.
        let count: usize = 1usize.wrapping_add(param_count).wrapping_add(extra).wrapping_add(has_frame_state);
        // Reallocate the buffer to make space for extra inputs.
        rt::object!(
            SmallVector<*mut Node, 19>,
            inputs = <SmallVector<*mut Node, 19>>::construct_with_size::<{ <SmallVector<*mut Node, 19>>::INLINE_SIZE }>(
                count,
                rt::zeroed!(allocator<*mut Node>)
            )
        );
        // Make room for the first argument at index 1, just after code.
        *<SmallVector<*mut Node, 19>>::index_mut(inputs, 0) = *args.index(0); // code
        *<SmallVector<*mut Node, 19>>::index_mut(inputs, 1) = implicit_first_arg;
        if param_count > 0 {
            rt::memcpy(
                <SmallVector<*mut Node, 19>>::index_mut(inputs, 2) as *mut rt::c_void,
                args.index(1) as *const rt::c_void,
                param_count.wrapping_mul(size_of::<*mut Node>()),
            );
        }
        // Add effect and control inputs.
        if has_frame_state != 0 {
            *<SmallVector<*mut Node, 19>>::index_mut(inputs, param_count.wrapping_add(2)) = frame_state;
        }
        *<SmallVector<*mut Node, 19>>::index_mut(inputs, param_count.wrapping_add(has_frame_state).wrapping_add(2)) =
            Self::effect(this);
        *<SmallVector<*mut Node, 19>>::index_mut(inputs, param_count.wrapping_add(has_frame_state).wrapping_add(3)) =
            Self::control(this);
        let call = TFGraph::new_node_with_input_count(
            Self::graph(this),
            op,
            count as i32,
            <SmallVector<*mut Node, 19>>::begin_mut(inputs),
            false,
        );
        // Return calls have no effect output. Other calls are the new effect node.
        if Operator::effect_output_count(op) > 0 {
            Self::set_effect(this, call);
        }
        call
    }

    #[inline]
    pub unsafe fn build_wasm_call(
        this: *mut Self,
        args: Vector<*mut Node>,
        rets: Vector<*mut Node>,
        implicit_first_arg: *mut Node,
        frame_state: *mut Node,
    ) {
        let call_descriptor = get_wasm_call_descriptor::<CanonicalValueType>(
            MachineGraph::zone((*this).mcgraph),
            (*this).wrapper_sig as *const Signature<CanonicalValueType>,
            WasmCallKind::WasmIndirectFunction,
            !frame_state.is_null(),
        );
        let op = CommonOperatorBuilder::call(MachineGraph::common((*this).mcgraph), call_descriptor);
        let call = Self::build_call_node(
            this,
            Signature::<CanonicalValueType>::parameter_count(
                (*this).wrapper_sig as *const Signature<CanonicalValueType>,
            ),
            args,
            implicit_first_arg,
            op,
            frame_state,
        );
        // TODO(manoskouk): These assume the call has control and effect outputs.
        Self::set_effect_control(this, call);
        let ret_count =
            Signature::<CanonicalValueType>::return_count((*this).wrapper_sig as *const Signature<CanonicalValueType>);
        if ret_count == 0 {
            // No return value.
            return;
        }
        if ret_count == 1 {
            // Only a single return value.
            *rets.index(0) = call;
        } else {
            // Create projections for all return values.
            for i in 0..ret_count {
                *rets.index(i) = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::projection(MachineGraph::common((*this).mcgraph), i),
                    call,
                    TFGraph::start(Self::graph(this)),
                );
            }
        }
    }

    /// Only call this function for code which is not reused across instantiations,
    /// as we do not patch the embedded js_context.
    #[inline]
    pub unsafe fn build_call_to_runtime_with_context(
        this: *mut Self,
        f: FunctionId,
        js_context: *mut Node,
        parameters: *mut *mut Node,
        parameter_count: i32,
    ) -> *mut Node {
        let fun = Runtime::function_for_id(f);
        let call_descriptor = Linkage::get_runtime_call_descriptor(
            MachineGraph::zone((*this).mcgraph),
            f,
            (*fun).nargs as i32,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            LazyDeoptOnThrow::new(false),
        );
        // The CEntryStub is loaded from the IsolateRoot so that generated code is
        // Isolate independent. At the moment this is only done for CEntryStub(1).
        let isolate_root = Self::build_load_isolate_root(this);
        let centry_id = builtin::WasmCEntry;
        let builtin_slot_offset = IsolateData::builtin_slot_offset(centry_id);
        let centry_stub = GraphAssembler::load_i32(
            &raw mut (*this).gasm.base,
            MachineType::Pointer(),
            isolate_root,
            builtin_slot_offset,
        );
        // TODO(titzer): allow arbitrary number of runtime arguments
        // At the moment we only allow 5 parameters. If more parameters are needed,
        // increase this constant accordingly.
        rt::local!(inputs, [*mut Node; (MAX_PARAMS + 6) as usize]);
        let mut count: i32 = 0;
        let v = count;
        count = v.wrapping_add(1);
        *(inputs as *mut *mut Node).offset(v as isize) = centry_stub;
        for i in 0..parameter_count {
            let v_2 = count;
            count = v_2.wrapping_add(1);
            *(inputs as *mut *mut Node).offset(v_2 as isize) = *parameters.offset(i as isize);
        }
        *(inputs as *mut *mut Node).offset({
            let v_2 = count;
            count = v_2.wrapping_add(1);
            v_2
        } as isize) = MachineGraph::external_constant((*this).mcgraph, ExternalReference::create_function_id(f)); // ref
        *(inputs as *mut *mut Node).offset({
            let v_2 = count;
            count = v_2.wrapping_add(1);
            v_2
        } as isize) = Self::int32_constant(this, (*fun).nargs as i32); // arity
        let v_2 = count;
        count = v_2.wrapping_add(1);
        *(inputs as *mut *mut Node).offset(v_2 as isize) = js_context; // js_context
        let v_3 = count;
        count = v_3.wrapping_add(1);
        *(inputs as *mut *mut Node).offset(v_3 as isize) = Self::effect(this);
        let v_4 = count;
        count = v_4.wrapping_add(1);
        *(inputs as *mut *mut Node).offset(v_4 as isize) = Self::control(this);
        GraphAssembler::call_i32(&raw mut (*this).gasm.base, call_descriptor, count, inputs as *mut *mut Node)
            .to_node_ptr()
    }
}

/// TODO(titzer): allow arbitrary number of runtime arguments
/// At the moment we only allow 5 parameters. If more parameters are needed,
/// increase this constant accordingly.
pub const MAX_PARAMS: i32 = 5;

impl WasmWrapperGraphBuilder {
    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { MachineGraph::graph((*this).mcgraph) }

    #[inline]
    pub unsafe fn lower_int64(this: *mut Self) {
        if MachineOperatorBuilder::is64(MachineGraph::machine((*this).mcgraph)) {
            return;
        }
        Int64Lowering::new(
            MachineGraph::graph((*this).mcgraph),
            MachineGraph::machine((*this).mcgraph),
            MachineGraph::common((*this).mcgraph),
            WasmGraphAssembler::simplified(&raw mut (*this).gasm),
            MachineGraph::zone((*this).mcgraph),
            create_machine_signature_canonical_value_type(
                MachineGraph::zone((*this).mcgraph),
                (*this).wrapper_sig as *const Signature<CanonicalValueType>,
                CallOrigin::CalledFromJS,
            ),
        );
    }

    #[inline]
    pub unsafe fn assert(this: *mut Self, condition: *mut Node, abort_reason: AbortReason) {
        if !FlagValues::DEBUG_CODE.to_bool() {
            return;
        }
        let mut check = Diamond::new(
            Self::graph(this),
            MachineGraph::common((*this).mcgraph),
            condition,
            BranchHint::True,
            BranchSemantics::Unspecified,
        );
        Diamond::chain_node(&raw mut check, Self::control(this));
        Self::set_control(this, check.if_false);
        let mut message_id = WasmGraphAssembler::number_constant(&raw mut (*this).gasm, abort_reason as i32 as f64);
        let old_effect = Self::effect(this);
        let call = Self::build_call_to_runtime_with_context(
            this,
            FunctionId::Abort,
            Self::no_context_constant(this),
            &raw mut message_id,
            1,
        );
        Node::replace_input(check.merge, 1, call);
        Self::set_effect_control_with_control(
            this,
            Diamond::effect_phi(&raw mut check, old_effect, Self::effect(this)),
            check.merge,
        );
    }

    #[inline]
    pub unsafe fn build_call_and_return(
        this: *mut Self,
        implicit_arg_handle: Handle<TrustedObject>,
        call_target: WasmCodePointer,
        args: *mut SmallVector<*mut Node, 16>,
        frame_state: *mut Node,
    ) -> *mut Node {
        let rets_count =
            Signature::<CanonicalValueType>::return_count((*this).wrapper_sig as *const Signature<CanonicalValueType>)
                as i32;
        rt::object!(
            SmallVector<*mut Node, 1>,
            rets = <SmallVector<*mut Node, 1>>::construct_with_size::<{ INLINE_SIZE_1 }>(
                rets_count as usize,
                rt::zeroed!(allocator<*mut Node>)
            )
        );
        // The target Wasm function is statically known when inlining into JS, so
        // embed its permanent WasmCodePointer and implicit_arg as constants
        // instead of reloading them through the in-sandbox SharedFunctionInfo at
        // runtime.
        *<SmallVector<*mut Node, 16>>::index_mut(args, 0) =
            MachineGraph::uint32_constant((*this).mcgraph, call_target.value());
        let implicit_arg = TFGraph::new_node_2(
            Self::graph(this),
            CommonOperatorBuilder::trusted_heap_constant(
                MachineGraph::common((*this).mcgraph),
                &Handle::<HeapObject>::from_handle::<TrustedObject>(implicit_arg_handle),
            ),
        );
        Self::build_wasm_call(
            this,
            vector_of::<SmallVector<*mut Node, 16>, *mut Node>(args),
            vector_of::<SmallVector<*mut Node, 1>, *mut Node>(rets),
            implicit_arg,
            frame_state,
        );
        let jsval: *mut Node = if Signature::<CanonicalValueType>::return_count(
            (*this).wrapper_sig as *const Signature<CanonicalValueType>,
        ) == 0
        {
            Self::undefined_value(this)
        } else if Signature::<CanonicalValueType>::return_count(
            (*this).wrapper_sig as *const Signature<CanonicalValueType>,
        ) == 1
        {
            *<SmallVector<*mut Node, 1>>::index_mut(rets, 0)
        } else {
            unreachable!()
        };
        jsval
    }

    #[inline]
    pub unsafe fn build_js_to_wasm_wrapper(
        this: *mut Self,
        frame_state: *mut Node,
        implicit_arg_handle: Handle<TrustedObject>,
        call_target: WasmCodePointer,
    ) {
        let wasm_param_count = Signature::<CanonicalValueType>::parameter_count(
            (*this).wrapper_sig as *const Signature<CanonicalValueType>,
        ) as i32;
        // Build the start and the JS parameter nodes.
        // TODO(saelo): this should probably be a constant with a descriptive name.
        // As far as I understand, it's the number of additional parameters in the
        // JS calling convention. Also there should be a static_assert here that it
        // matches the number of parameters in the JSTrampolineDescriptor?
        // static_assert
        Self::start(this, wasm_param_count.wrapping_add(6) as u32);
        // Create the js_context parameter.
        let js_context = Self::param(
            this,
            Linkage::get_js_call_context_param_index(wasm_param_count.wrapping_add(1)),
            c"%context".as_ptr(),
        );
        if !is_js_compatible_signature((*this).wrapper_sig) {
            // Throw a type_error. Use the js_context of the calling javascript
            // function (passed as a parameter), such that the generated code is
            // js_context independent.
            Self::build_call_to_runtime_with_context(
                this,
                FunctionId::WasmThrowJSTypeError,
                js_context,
                std::ptr::null_mut::<*mut Node>(),
                0,
            );
            Self::terminate_throw(this, Self::effect(this), Self::control(this));
            return;
        }
        let args_count = wasm_param_count.wrapping_add(1); // +1 for wasm_code.
        // Prepare Param() nodes. Param() nodes can only be created once,
        // so we need to use the same nodes along all possible transformation paths.
        rt::object!(
            SmallVector<*mut Node, 16>,
            params = <SmallVector<*mut Node, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(
                args_count as usize,
                rt::zeroed!(allocator<*mut Node>)
            )
        );
        for i in 0..wasm_param_count {
            *<SmallVector<*mut Node, 16>>::index_mut(params, i as usize) =
                Self::param(this, i + 1, std::ptr::null::<i8>()); // Skip the receiver.
        }
        // Convert JS parameters to wasm numbers using the default transformation
        // and build the call.
        rt::object!(
            SmallVector<*mut Node, 16>,
            args = <SmallVector<*mut Node, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(
                args_count as usize,
                rt::zeroed!(allocator<*mut Node>)
            )
        );
        for i in 0..wasm_param_count {
            let mut wasm_param = *<SmallVector<*mut Node, 16>>::index_mut(params, i as usize);
            // For Float32 parameters
            // we set UseInfo::checked_number_or_oddball_as_float64 in
            // simplified-lowering and we need to add here a conversion from Float64
            // to Float32.
            if matches!(
                Signature::<CanonicalValueType>::get_param(
                    (*this).wrapper_sig as *const Signature<CanonicalValueType>,
                    i as usize
                )
                .base
                .kind(),
                ValueKind::F32
            ) {
                wasm_param = GraphAssembler::truncate_float64_to_float32(&raw mut (*this).gasm.base, wasm_param);
            }
            *<SmallVector<*mut Node, 16>>::index_mut(args, (i + 1) as usize) = wasm_param;
        }
        let jsval: *mut Node = {
            rt::temp!(t, SmallVector<*mut Node, 16>);
            <SmallVector<*mut Node, 16>>::construct_copy::<{ INLINE_SIZE_16 }>(t.p(), args);
            Self::build_call_and_return(this, implicit_arg_handle, call_target, t.live(), frame_state)
        };
        Self::return_(this, jsval);
        if contains_int64((*this).wrapper_sig) {
            Self::lower_int64(this);
        }
    }
}

impl rt::Destroy for WasmWrapperGraphBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmWrapperGraphBuilder) { WasmWrapperGraphBuilder::destroy(this) }
}

pub unsafe fn build_inlined_js_to_wasm_wrapper(
    zone: *mut Zone,
    mcgraph: *mut MachineGraph,
    signature: *const CanonicalSig,
    isolate: *mut Isolate,
    frame_state: *mut Node,
    implicit_arg: Handle<TrustedObject>,
    call_target: WasmCodePointer,
) {
    rt::object!(builder = WasmWrapperGraphBuilder::construct(zone, mcgraph, signature, isolate));
    WasmWrapperGraphBuilder::build_js_to_wasm_wrapper(builder, frame_state, implicit_arg, call_target);
}

/// Returns a TurboshaftCompilationJob object for a JS to Wasm wrapper.
pub unsafe fn new_js_to_wasm_compilation_job(
    isolate: *mut Isolate,
    sig: *const CanonicalSig,
) -> unique_ptr<OptimizedCompilationJob, default_delete<OptimizedCompilationJob>> {
    let info = WrapperCompilationInfo {
        code_kind: CodeKind::JS_TO_WASM_FUNCTION,
        import_kind: DEFAULT_IMPORT_CALL_KIND,
        expected_arity: 0,
        suspend: Suspend::NoSuspend,
    };
    unique_ptr::<OptimizedCompilationJob, default_delete<OptimizedCompilationJob>>::from_unique_ptr::<
        unique_ptr<TurboshaftCompilationJob, default_delete<TurboshaftCompilationJob>>,
        TurboshaftCompilationJob,
    >(
        &mut rt::scoped(Pipeline::new_wasm_turboshaft_wrapper_compilation_job(
            isolate,
            sig,
            info,
            WasmExportedFunction::get_debug_name(sig),
            &wasm_assembler_options(),
        ))
        .0,
    )
}

pub unsafe fn compile_wasm_import_call_wrapper(
    ret: *mut WasmCompilationResult,
    kind: ImportCallKind,
    sig: *const CanonicalSig,
    expected_arity: i32,
    suspend: Suspend,
) {
    let mut start_time = TimeTicks::new();
    if V8_FLAGS.trace_wasm_compilation_times.to_bool() {
        start_time = TimeTicks::now();
    }
    // Build a name in the form "wasm-to-js-<kind>-<signature>".
    let max_name_len: usize = 128;
    rt::local!(func_name, [i8; 128]);
    let name_prefix_len = sn_print_f(
        <span<i8>>::from_r(vector_of_with_size::<*mut i8, Vector<i8>>(func_name as *mut i8, max_name_len)),
        c"wasm-to-js-%d-".as_ptr(),
        rt::va!(kind as i32),
    );
    print_signature(
        vector_of_with_size::<*mut i8, Vector<i8>>(func_name as *mut i8, max_name_len).add(name_prefix_len as usize),
        sig,
        b'-' as i8,
    );
    Pipeline::generate_code_for_wasm_native_stub_from_turboshaft(
        ret,
        sig,
        WrapperCompilationInfo { code_kind: CodeKind::WASM_TO_JS_FUNCTION, import_kind: kind, expected_arity, suspend },
        func_name as *const i8,
        &wasm_stub_assembler_options(),
        DirectHandle::<JSReceiver>::new(),
    );
    let _result = rt::guard(ret);
    if V8_FLAGS.trace_wasm_compilation_times.to_bool() {
        let time = TimeTicks::now().base.sub(start_time);
        let codesize = CodeDesc::body_size(&raw const (*ret).code_desc);
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            ostream::shl(
                shl_2::<StdoutStream, i32>(
                    shl::<StdoutStream, 16>(
                        shl_2::<StdoutStream, isize>(
                            shl::<StdoutStream, 8>(
                                shl::<StdoutStream, 128>(
                                    shl::<StdoutStream, 27>(t.live(), rt::literal(b"Compiled WasmToJS wrapper \0")),
                                    func_name,
                                ),
                                rt::literal(b", took \0"),
                            ),
                            TimeDelta::in_microseconds(&raw const time),
                        ),
                        c" μs; codesize ".as_ptr() as *const [i8; 16],
                    ),
                    codesize,
                ) as *mut ostream,
                Some(endl),
            );
        }
    }
    core::mem::forget(_result);
}

pub unsafe fn compile_wasm_stack_entry_wrapper(ret: *mut WasmCompilationResult, sig: *const CanonicalSig) {
    let mut start_time = TimeTicks::new();
    if V8_FLAGS.trace_wasm_compilation_times.to_bool() {
        start_time = TimeTicks::now();
    }
    // Build a name in the form "wasm-continuation-<signature>".
    rt::local!(func_name, [i8; 128]);
    let name_prefix_len =
        sn_print_f(<span<i8>>::from_r(array_vector::<i8, 128>(func_name)), c"wasm-continuation-".as_ptr(), rt::va!());
    print_signature(array_vector::<i8, 128>(func_name).add(name_prefix_len as usize), sig, b'-' as i8);
    Pipeline::generate_code_for_wasm_native_stub_from_turboshaft(
        ret,
        sig,
        WrapperCompilationInfo {
            code_kind: CodeKind::WASM_STACK_ENTRY,
            import_kind: DEFAULT_IMPORT_CALL_KIND,
            expected_arity: 0,
            suspend: Suspend::NoSuspend,
        },
        func_name as *const i8,
        &wasm_stub_assembler_options(),
        DirectHandle::<JSReceiver>::new(),
    );
    let _result = rt::guard(ret);
    if V8_FLAGS.trace_wasm_compilation_times.to_bool() {
        let time = TimeTicks::now().base.sub(start_time);
        let codesize = CodeDesc::body_size(&raw const (*ret).code_desc);
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            ostream::shl(
                shl_2::<StdoutStream, i32>(
                    shl::<StdoutStream, 16>(
                        shl_2::<StdoutStream, isize>(
                            shl::<StdoutStream, 8>(
                                shl::<StdoutStream, 128>(
                                    shl::<StdoutStream, 35>(
                                        t.live(),
                                        rt::literal(b"Compiled WasmContinuation wrapper \0"),
                                    ),
                                    func_name,
                                ),
                                rt::literal(b", took \0"),
                            ),
                            TimeDelta::in_microseconds(&raw const time),
                        ),
                        c" μs; codesize ".as_ptr() as *const [i8; 16],
                    ),
                    codesize,
                ) as *mut ostream,
                Some(endl),
            );
        }
    }
    core::mem::forget(_result);
}

/// Compiles a host call wrapper, which allows Wasm to call host functions.
pub unsafe fn compile_wasm_capi_call_wrapper(ret: *mut WasmCompilationResult, sig: *const CanonicalSig) {
    Pipeline::generate_code_for_wasm_native_stub_from_turboshaft(
        ret,
        sig,
        WrapperCompilationInfo {
            code_kind: CodeKind::WASM_TO_CAPI_FUNCTION,
            import_kind: DEFAULT_IMPORT_CALL_KIND,
            expected_arity: 0,
            suspend: Suspend::NoSuspend,
        },
        c"WasmCapiCall".as_ptr(),
        &wasm_stub_assembler_options(),
        DirectHandle::<JSReceiver>::new(),
    );
}

/// Compiles a wrapper to call a Fast API function from Wasm.
pub unsafe fn compile_wasm_js_fast_call_wrapper(
    ret: *mut WasmCompilationResult,
    sig: *const CanonicalSig,
    callable: DirectHandle<JSReceiver>,
) {
    Pipeline::generate_code_for_wasm_native_stub_from_turboshaft(
        ret,
        sig,
        WrapperCompilationInfo {
            code_kind: CodeKind::WASM_TO_JS_FUNCTION,
            import_kind: ImportCallKind::WasmToJSFastApi,
            expected_arity: 0,
            suspend: Suspend::NoSuspend,
        },
        c"WasmJSFastApiCall".as_ptr(),
        &wasm_stub_assembler_options(),
        callable,
    );
}

pub unsafe fn compile_c_wasm_entry(isolate: *mut Isolate, sig: *const CanonicalSig) -> Handle<Code> {
    // Build a name in the form "c-wasm-entry:<params>:<returns>".
    let max_name_len: usize = 128;
    let name_prefix_len: usize = 13;
    rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, name_buffer = UniquePtrArray_2::<[i8; 0], *mut i8>::with_ptr(rt::operator_new_array(max_name_len * size_of::<i8>()) as *mut i8));
    rt::memcpy_inline(
        name_buffer.get() as *mut rt::c_void,
        c"c-wasm-entry:".as_ptr() as *const rt::c_void,
        name_prefix_len,
    );
    print_signature(
        vector_of_with_size::<*mut i8, Vector<i8>>(name_buffer.get(), max_name_len).add(name_prefix_len),
        sig,
        b':' as i8,
    );
    // Run the compilation job synchronously.
    rt::scoped!(unique_ptr<TurboshaftCompilationJob, default_delete<TurboshaftCompilationJob>>, job = Pipeline::new_wasm_turboshaft_wrapper_compilation_job(isolate, sig, WrapperCompilationInfo { code_kind: CodeKind::C_WASM_ENTRY, import_kind: DEFAULT_IMPORT_CALL_KIND, expected_arity: 0, suspend: Suspend::NoSuspend }, UniquePtrArray_2::<[i8; 0], *mut i8>::new_move(&raw mut name_buffer), &AssemblerOptions::default(isolate)));
    let _cmp = cmp_ne_impl_compilation_job_status(
        OptimizedCompilationJob::execute_job(
            job.arrow() as *mut OptimizedCompilationJob,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
            std::ptr::null_mut::<LocalIsolate>(),
        ),
        CompilationJobStatus::FAILED,
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"job->ExecuteJob(isolate->counters()->runtime_call_stats(), nullptr) != CompilationJob::FAILED"
    );
    let _cmp = cmp_ne_impl_compilation_job_status(
        OptimizedCompilationJob::finalize_job(job.arrow() as *mut OptimizedCompilationJob, isolate),
        CompilationJobStatus::FAILED,
    );
    rt::check!(_cmp, v8_fatal, c"job->FinalizeJob(isolate) != CompilationJob::FAILED");
    OptimizedCompilationInfo::code(TurboshaftCompilationJob::compilation_info(job.arrow()))
}

pub unsafe fn wasm_assembler_options() -> AssemblerOptions {
    // Relocation info required to serialize {WasmCode} for proper functions.
    AssemblerOptions {
        record_reloc_info_for_serialization: true,
        enable_root_relative_access: false,
        enable_simulator_code: false,
        isolate_independent_code: false,
        builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
        use_pc_relative_calls_and_jumps_for_mksnapshot: false,
        generating_embedded_builtin: false,
        code_range_base: 0,
        collect_win64_unwind_info: false,
        emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
        is_wasm: true,
    }
}

pub unsafe fn wasm_stub_assembler_options() -> AssemblerOptions {
    // Relocation info not necessary because stubs are not serialized.
    // TODO(jkummerow): Would it be better to have a far jump table in
    // the wrapper cache's code space, and call builtins through that?
    AssemblerOptions {
        record_reloc_info_for_serialization: false,
        enable_root_relative_access: false,
        enable_simulator_code: false,
        isolate_independent_code: false,
        builtin_call_jump_mode: BuiltinCallJumpMode::Indirect,
        use_pc_relative_calls_and_jumps_for_mksnapshot: false,
        generating_embedded_builtin: false,
        code_range_base: 0,
        collect_win64_unwind_info: false,
        emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
        is_wasm: true,
    }
}
