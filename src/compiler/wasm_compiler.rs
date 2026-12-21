// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-compiler.cc, src/compiler/wasm-compiler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, default_delete, unique_ptr};
use crate::lib::ostream::{ostream, shl, shl_2, shl_4};
use crate::lib::span::span;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strings::snprintf;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, Validation};
use crate::src::base::vector::{Vector, array_vector, vector_of, vector_of_with_size};
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::compiler::{CompilationJobStatus, OptimizedCompilationJob};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::codegen::signature::{FunctionSig, MachineSignature, Signature, SignatureBuilder};
use crate::src::common::globals::{BranchHint, MIN_PARAMETER_INDEX, WasmCodePointer};
use crate::src::compiler::common_operator::BranchSemantics;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::diamond::Diamond;
use crate::src::compiler::int64_lowering::Int64Lowering;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turboshaft::wasm_turboshaft_compiler::TurboshaftCompilationJob;
use crate::src::compiler::wasm_compiler_definitions::{WasmCallKind, get_wasm_call_descriptor};
use crate::src::compiler::wasm_graph_assembler::WasmGraphAssembler;
use crate::src::compiler::wasm_inlining_into_js::WasmIntoJSInliner;
use crate::src::copies::base::small_vector::{INLINE_SIZE_1, INLINE_SIZE_16};
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::compilation_environment::WireBytesStorage;
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_compiler::{ALREADY_VALIDATED, AssumptionsJournal, WasmCompilationResult};
use crate::src::wasm::module_instantiate::{DEFAULT_IMPORT_CALL_KIND, ImportCallKind, Suspend, WrapperCompilationInfo};
use crate::src::wasm::value_type::{CanonicalSig, CanonicalValueType, ValueKind, WASM_I64};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::print_signature;
use crate::src::wasm::wasm_objects::WasmExportedFunction;
use crate::src::wasm::wasm_opcodes::is_js_compatible_signature;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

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

pub static C_WASM_ENTRY_SIG: rt::Const<MachineSignature> =
    rt::Const::new(MachineSignature { return_count: 1, parameter_count: 4, reps: C_WASM_ENTRY_SIG_TYPES.p().cast() });

#[inline]
pub unsafe fn c_wasm_entry_signature() -> Ptr<MachineSignature> { C_WASM_ENTRY_SIG.p() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationData {
    pub func_body: Ptr<FunctionBody>,
    pub wire_bytes_storage: Ptr<WireBytesStorage>,
    pub node_origins: Ptr<NodeOriginTable>,
    pub assumptions: unique_ptr<AssumptionsJournal, default_delete<AssumptionsJournal>>,
    pub source_positions: Ptr<SourcePositionTable>,
    pub func_index: i32,
    pub validate_callees: Validation,
}

impl WasmCompilationData {
    #[inline]
    pub unsafe fn destroy(&self) { self.assumptions.destroy::<(), (), (), ()>(); }

    #[inline]
    pub unsafe fn new(func_body: Ptr<FunctionBody>) -> Self {
        Self {
            func_body,
            wire_bytes_storage: Ptr::null(),
            node_origins: Ptr::null(),
            assumptions: unique_ptr::new(),
            source_positions: Ptr::null(),
            func_index: 0,
            validate_callees: ALREADY_VALIDATED,
        }
    }

    #[inline]
    pub unsafe fn body_size(&self) -> usize { rt::ptr_diff(self.func_body.end, self.func_body.start) as usize }
}

impl rt::Destroy for WasmCompilationData {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCompilationData) { WasmCompilationData::destroy(&*this) }
}

pub unsafe fn contains_int64(sig: Ptr<CanonicalSig>) -> bool {
    let range = sig.all();
    for type_ in rt::values(range.begin(), range.end()) {
        if WASM_I64.eq_canonical_value_type(type_) {
            return true;
        }
    }
    false
}

pub unsafe fn try_wasm_inlining(
    fct_index: i32,
    native_module: Ptr<NativeModule>,
    inlining_id: i32,
    mcgraph: Ptr<MachineGraph>,
    spt: Ptr<SourcePositionTable>,
) -> bool {
    rt::dcheck!(native_module.has_wire_bytes());
    let module = native_module.module();
    let inlinee = module.functions.index(fct_index as usize);
    // TODO(mliedtke): What would be a proper maximum size?
    let max_wasm_inlinee_size: u32 = 30;
    if inlinee.code.length() > max_wasm_inlinee_size {
        if V8_FLAGS.trace_turbo_inlining.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 2>(
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 4>(
                            shl_2(
                                shl::<_, 64>(
                                    t,
                                    Ptr::new(rt::literal(
                                        b"- not inlining: function body is larger than max inlinee size (\0",
                                    )),
                                ),
                                inlinee.code.length(),
                            ),
                            Ptr::new(rt::literal(b" > \0")),
                        ),
                        max_wasm_inlinee_size,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                ),
                Ptr::new(rt::literal(b"\n\0")),
            );
        }
        return false;
    }
    if inlinee.imported {
        if V8_FLAGS.trace_turbo_inlining.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 2>(
                shl::<_, 37>(t, Ptr::new(rt::literal(b"- not inlining: function is imported\0"))),
                Ptr::new(rt::literal(b"\n\0")),
            );
        }
        return false;
    }
    if native_module.compilation_state().detected_features().has_shared() {
        // The Turbofan Wasm code has not been updated to support the experimental
        // shared-everything feature. It is unlikely that it will become
        // non-experimental any time soon while we plan to remove the Turbofan code
        // soon.
        if V8_FLAGS.trace_turbo_inlining.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 2>(
                shl::<_, 58>(t, Ptr::new(rt::literal(b"- not inlining: module uses experimental 'shared' feature\0"))),
                Ptr::new(rt::literal(b"\n\0")),
            );
        }
        return false;
    }
    let bytes =
        native_module.wire_bytes().sub_vector(inlinee.code.offset() as usize, inlinee.code.end_offset() as usize);
    let inlinee_body = FunctionBody::new(inlinee.sig, inlinee.code.offset(), bytes.begin(), bytes.end());
    let result = WasmIntoJSInliner::try_inlining(
        mcgraph.graph().zone(),
        module,
        mcgraph,
        inlinee_body.p(),
        bytes,
        spt,
        inlining_id,
    );
    if V8_FLAGS.trace_turbo_inlining.to_value() {
        rt::object!(t = StdoutStream::construct());
        shl::<_, 2>(
            shl_4::<_, Ptr<i8>, _>(
                t,
                if result {
                    c"- inlining Wasm function".p()
                } else {
                    c"- not inlining: function body contains unsupported instructions".p()
                },
            ),
            Ptr::new(rt::literal(b"\n\0")),
        );
    }
    result
}

pub unsafe fn create_machine_signature_canonical_value_type(
    zone: Ptr<Zone>,
    sig: Ptr<Signature<CanonicalValueType>>,
    origin: CallOrigin,
) -> Ptr<Signature<MachineRepresentation>> {
    let builder = SignatureBuilder::<Signature<MachineRepresentation>, MachineRepresentation>::new(
        zone,
        sig.return_count(),
        sig.parameter_count(),
    );
    let range = sig.returns();
    for ret_ in rt::values(range.begin(), range.end()) {
        if matches!(origin, CallOrigin::CalledFromJS) {
            builder.add_return(MachineRepresentation::Tagged);
        } else {
            builder.add_return(ret_.machine_representation());
        }
    }
    let range_2 = sig.parameters();
    for param in rt::values(range_2.begin(), range_2.end()) {
        if matches!(origin, CallOrigin::CalledFromJS) {
            // Parameters coming from JavaScript are always tagged values. Especially
            // when the signature says that it's an I64 value, then a BigInt object is
            // provided by JavaScript, and not two 32-bit parameters.
            builder.add_param(MachineRepresentation::Tagged);
        } else {
            builder.add_param(param.machine_representation());
        }
    }
    builder.get()
}

pub unsafe fn create_machine_signature_value_type(
    zone: Ptr<Zone>,
    sig: Ptr<FunctionSig>,
    origin: CallOrigin,
) -> Ptr<Signature<MachineRepresentation>> {
    let builder = SignatureBuilder::<Signature<MachineRepresentation>, MachineRepresentation>::new(
        zone,
        sig.return_count(),
        sig.parameter_count(),
    );
    let range = sig.returns();
    for ret_ in rt::values(range.begin(), range.end()) {
        if matches!(origin, CallOrigin::CalledFromJS) {
            builder.add_return(MachineRepresentation::Tagged);
        } else {
            builder.add_return(ret_.machine_representation());
        }
    }
    let range_2 = sig.parameters();
    for param in rt::values(range_2.begin(), range_2.end()) {
        if matches!(origin, CallOrigin::CalledFromJS) {
            // Parameters coming from JavaScript are always tagged values. Especially
            // when the signature says that it's an I64 value, then a BigInt object is
            // provided by JavaScript, and not two 32-bit parameters.
            builder.add_param(MachineRepresentation::Tagged);
        } else {
            builder.add_param(param.machine_representation());
        }
    }
    builder.get()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperGraphBuilder {
    pub gasm: WasmGraphAssembler,
    pub zone: Ptr<Zone>,
    pub mcgraph: Ptr<MachineGraph>,
    pub parameters: Ptr<Ptr<Node>>,
    pub wrapper_sig: Ptr<CanonicalSig>,
    pub isolate: Ptr<Isolate>,
}

impl WasmWrapperGraphBuilder {
    #[inline]
    pub unsafe fn destroy(&self) { self.gasm.destroy(); }

    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        mcgraph: Ptr<MachineGraph>,
        wrapper_sig: Ptr<CanonicalSig>,
        isolate: Ptr<Isolate>,
    ) {
        self.gasm.construct(mcgraph, zone);
        self.m().zone = zone;
        self.m().mcgraph = mcgraph;
        self.m().parameters = Ptr::null();
        self.m().wrapper_sig = wrapper_sig;
        self.m().isolate = isolate;
        rt::dcheck!(!self.mcgraph.is_null());
        rt::dcheck!(!self.isolate.is_null());
    }

    #[inline]
    pub unsafe fn start(&self, params: u32) {
        let start = self.graph().new_node_2(self.mcgraph.common().start(params as i32));
        self.graph().set_start(start);
        self.set_effect_control(start);
        // Initialize parameter nodes.
        self.m().parameters = self.zone.allocate_array::<Ptr<Node>>(params as usize);
        for i in 0..params {
            *self.parameters.offset(i as isize).m() = Ptr::null();
        }
        // Initialize closure check.
        let param = self.param(Linkage::JS_CALL_CLOSURE_PARAM_INDEX, c"%closure".p());
        if FlagValues::DEBUG_CODE.to_value() {
            self.assert(
                self.gasm.has_instance_type_in_range(
                    param,
                    instance_types::FIRST_JS_FUNCTION_TYPE,
                    instance_types::LAST_JS_FUNCTION_TYPE,
                ),
                AbortReason::UnexpectedInstanceType,
            );
        }
        self.graph().set_end(self.graph().new_node_2(self.mcgraph.common().end(0)));
    }

    #[inline]
    pub unsafe fn param(&self, index: i32, debug_name: Ptr<i8>) -> Ptr<Node> {
        rt::dcheck!(!self.graph().start().is_null());
        // Turbofan allows negative parameter indices.
        rt::dcheck!(index >= MIN_PARAMETER_INDEX);
        let array_index = index.wrapping_sub(MIN_PARAMETER_INDEX);
        if (*self.parameters.offset(array_index as isize)).is_null() {
            *self.parameters.offset(array_index as isize).m() = self
                .graph()
                .new_node_with_node(self.mcgraph.common().parameter(index, debug_name), self.graph().start());
        }
        *self.parameters.offset(array_index as isize)
    }

    #[inline]
    pub unsafe fn terminate_throw(&self, effect: Ptr<Node>, control: Ptr<Node>) {
        let terminate = self.graph().new_node_with_2_nodes(self.mcgraph.common().throw(), effect, control);
        self.gasm.merge_control_to_end(terminate);
        self.gasm.initialize_effect_control(Ptr::null(), Ptr::null());
    }

    #[inline]
    pub unsafe fn no_context_constant(&self) -> Ptr<Node> { self.mcgraph.int_ptr_constant(0) }

    #[inline]
    pub unsafe fn build_load_isolate_root(&self) -> Ptr<Node> {
        self.mcgraph.int_ptr_constant(self.isolate.isolate_root() as isize)
    }

    #[inline]
    pub unsafe fn int32_constant(&self, value: i32) -> Ptr<Node> { self.mcgraph.int32_constant(value) }

    #[inline]
    pub unsafe fn undefined_value(&self) -> Ptr<Node> {
        self.graph().new_node_2(
            self.mcgraph.common().heap_constant(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(
                self.isolate.factory().undefined_value(),
            ))),
        )
    }

    #[inline]
    pub unsafe fn return_(&self, val: Ptr<Node>) -> Ptr<Node> {
        let mut buf: [Ptr<Node>; 4] = [self.int32_constant(0), val, self.effect(), self.control()];
        let ret_ = self.graph().new_node_with_input_count(self.mcgraph.common().return_(1), 4, buf.p().cast(), false);
        self.gasm.merge_control_to_end(ret_);
        ret_
    }

    #[inline]
    pub unsafe fn effect(&self) -> Ptr<Node> { self.gasm.effect().to_node_ptr() }

    #[inline]
    pub unsafe fn control(&self) -> Ptr<Node> { self.gasm.control().to_node_ptr() }

    #[inline]
    pub unsafe fn set_effect(&self, node: Ptr<Node>) -> Ptr<Node> {
        self.set_effect_control_with_control(node, self.control());
        node
    }

    #[inline]
    pub unsafe fn set_control(&self, node: Ptr<Node>) -> Ptr<Node> {
        self.set_effect_control_with_control(self.effect(), node);
        node
    }

    #[inline]
    pub unsafe fn set_effect_control_with_control(&self, effect: Ptr<Node>, control: Ptr<Node>) {
        self.gasm.initialize_effect_control(effect, control);
    }

    #[inline]
    pub unsafe fn set_effect_control(&self, effect_and_control: Ptr<Node>) -> Ptr<Node> {
        self.set_effect_control_with_control(effect_and_control, effect_and_control);
        effect_and_control
    }

    #[inline]
    pub unsafe fn build_call_node(
        &self,
        param_count: usize,
        args: Vector<Ptr<Node>>,
        implicit_first_arg: Ptr<Node>,
        op: Ptr<Operator>,
        frame_state: Ptr<Node>,
    ) -> Ptr<Node> {
        let has_frame_state = if !frame_state.is_null() { 1i32 } else { 0i32 } as usize;
        let extra: usize = 3; // instance_node, effect, and control.
        let count: usize = 1usize.wrapping_add(param_count).wrapping_add(extra).wrapping_add(has_frame_state);
        // Reallocate the buffer to make space for extra inputs.
        rt::object!(
            SmallVector<Ptr<Node>, 19>,
            inputs = <SmallVector<Ptr<Node>, 19>>::construct_with_size::<{ <SmallVector<Ptr<Node>, 19>>::INLINE_SIZE }>(
                count,
                rt::zeroed!(allocator<Ptr<Node>>)
            )
        );
        // DCHECK_EQ(1 + param_count, args.size());
        // Make room for the first argument at index 1, just after code.
        *inputs.index_mut(0).m() = *args.index(0); // code
        *inputs.index_mut(1).m() = implicit_first_arg;
        if param_count > 0 {
            rt::memcpy(
                inputs.index_mut(2).cast::<rt::c_void>(),
                args.index(1).cast::<rt::c_void>(),
                param_count.wrapping_mul(size_of::<Ptr<Node>>()),
            );
        }
        // Add effect and control inputs.
        if has_frame_state != 0 {
            *inputs.index_mut(param_count.wrapping_add(2)).m() = frame_state;
        }
        *inputs.index_mut(param_count.wrapping_add(has_frame_state).wrapping_add(2)).m() = self.effect();
        *inputs.index_mut(param_count.wrapping_add(has_frame_state).wrapping_add(3)).m() = self.control();
        let call = self.graph().new_node_with_input_count(op, count as i32, inputs.begin_mut(), false);
        // Return calls have no effect output. Other calls are the new effect node.
        if op.effect_output_count() > 0 {
            self.set_effect(call);
        }
        call
    }

    #[inline]
    pub unsafe fn build_wasm_call(
        &self,
        args: Vector<Ptr<Node>>,
        rets: Vector<Ptr<Node>>,
        implicit_first_arg: Ptr<Node>,
        frame_state: Ptr<Node>,
    ) {
        let call_descriptor = get_wasm_call_descriptor::<CanonicalValueType>(
            self.mcgraph.zone(),
            self.wrapper_sig.cast(),
            WasmCallKind::WasmIndirectFunction,
            !frame_state.is_null(),
        );
        let op = self.mcgraph.common().call(call_descriptor);
        let call = self.build_call_node(self.wrapper_sig.parameter_count(), args, implicit_first_arg, op, frame_state);
        // TODO(manoskouk): These assume the call has control and effect outputs.
        rt::dcheck!(op.control_output_count() > 0);
        rt::dcheck!(op.effect_output_count() > 0);
        self.set_effect_control(call);
        let ret_count = self.wrapper_sig.return_count();
        if ret_count == 0 {
            // No return value.
            return;
        }
        // DCHECK_EQ(ret_count, rets.size());
        if ret_count == 1 {
            // Only a single return value.
            *rets.index(0).m() = call;
        } else {
            // Create projections for all return values.
            for i in 0..ret_count {
                *rets.index(i).m() =
                    self.graph().new_node_with_2_nodes(self.mcgraph.common().projection(i), call, self.graph().start());
            }
        }
    }

    /// Only call this function for code which is not reused across instantiations,
    /// as we do not patch the embedded js_context.
    #[inline]
    pub unsafe fn build_call_to_runtime_with_context(
        &self,
        f: FunctionId,
        js_context: Ptr<Node>,
        parameters: Ptr<Ptr<Node>>,
        parameter_count: i32,
    ) -> Ptr<Node> {
        let fun = Runtime::function_for_id(f);
        let call_descriptor = Linkage::get_runtime_call_descriptor(
            self.mcgraph.zone(),
            f,
            fun.nargs as i32,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            LazyDeoptOnThrow::new(false),
        );
        // The CEntryStub is loaded from the IsolateRoot so that generated code is
        // Isolate independent. At the moment this is only done for CEntryStub(1).
        let isolate_root = self.build_load_isolate_root();
        rt::dcheck!(1 == fun.result_size);
        let centry_id = builtin::WasmCEntry;
        let builtin_slot_offset = IsolateData::builtin_slot_offset(centry_id);
        let centry_stub = self.gasm.load_i32(MachineType::Pointer(), isolate_root, builtin_slot_offset);
        // TODO(titzer): allow arbitrary number of runtime arguments
        // At the moment we only allow 5 parameters. If more parameters are needed,
        // increase this constant accordingly.
        rt::dcheck!(MAX_PARAMS >= parameter_count);
        rt::local!(inputs, [Ptr<Node>; (MAX_PARAMS + 6) as usize]);
        let mut count: i32 = 0;
        let v = count;
        count = v.wrapping_add(1);
        *inputs.cast::<Ptr<Node>>().offset(v as isize).m() = centry_stub;
        for i in 0..parameter_count {
            let v_2 = count;
            count = v_2.wrapping_add(1);
            *inputs.cast::<Ptr<Node>>().offset(v_2 as isize).m() = *parameters.offset(i as isize);
        }
        *inputs
            .cast::<Ptr<Node>>()
            .offset({
                let v_2 = count;
                count = v_2.wrapping_add(1);
                v_2
            } as isize)
            .m() = self.mcgraph.external_constant(ExternalReference::create_function_id(f)); // ref
        *inputs
            .cast::<Ptr<Node>>()
            .offset({
                let v_2 = count;
                count = v_2.wrapping_add(1);
                v_2
            } as isize)
            .m() = self.int32_constant(fun.nargs as i32); // arity
        let v_2 = count;
        count = v_2.wrapping_add(1);
        *inputs.cast::<Ptr<Node>>().offset(v_2 as isize).m() = js_context; // js_context
        let v_3 = count;
        count = v_3.wrapping_add(1);
        *inputs.cast::<Ptr<Node>>().offset(v_3 as isize).m() = self.effect();
        let v_4 = count;
        count = v_4.wrapping_add(1);
        *inputs.cast::<Ptr<Node>>().offset(v_4 as isize).m() = self.control();
        self.gasm.call_i32(call_descriptor, count, inputs.cast()).to_node_ptr()
    }
}

/// TODO(titzer): allow arbitrary number of runtime arguments
/// At the moment we only allow 5 parameters. If more parameters are needed,
/// increase this constant accordingly.
pub const MAX_PARAMS: i32 = 5;

impl WasmWrapperGraphBuilder {
    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.mcgraph.graph() }

    #[inline]
    pub unsafe fn lower_int64(&self) {
        if self.mcgraph.machine().is64() {
            return;
        }
        Int64Lowering::new(
            self.mcgraph.graph(),
            self.mcgraph.machine(),
            self.mcgraph.common(),
            self.gasm.simplified(),
            self.mcgraph.zone(),
            create_machine_signature_canonical_value_type(
                self.mcgraph.zone(),
                self.wrapper_sig.cast(),
                CallOrigin::CalledFromJS,
            ),
        );
    }

    #[inline]
    pub unsafe fn assert(&self, condition: Ptr<Node>, abort_reason: AbortReason) {
        if !FlagValues::DEBUG_CODE.to_value() {
            return;
        }
        let check = Diamond::new(
            self.graph(),
            self.mcgraph.common(),
            condition,
            BranchHint::True,
            BranchSemantics::Unspecified,
        );
        check.chain_node(self.control());
        self.set_control(check.if_false);
        let mut message_id = self.gasm.number_constant(abort_reason as i32 as f64);
        let old_effect = self.effect();
        let call =
            self.build_call_to_runtime_with_context(FunctionId::Abort, self.no_context_constant(), message_id.p(), 1);
        check.merge.replace_input(1, call);
        self.set_effect_control_with_control(check.effect_phi(old_effect, self.effect()), check.merge);
    }

    #[inline]
    pub unsafe fn build_call_and_return(
        &self,
        implicit_arg_handle: Handle_2<TrustedObject>,
        call_target: WasmCodePointer,
        args: Ptr<SmallVector<Ptr<Node>, 16>>,
        frame_state: Ptr<Node>,
    ) -> Ptr<Node> {
        let rets_count = self.wrapper_sig.return_count() as i32;
        rt::object!(
            SmallVector<Ptr<Node>, 1>,
            rets = <SmallVector<Ptr<Node>, 1>>::construct_with_size::<{ INLINE_SIZE_1 }>(
                rets_count as usize,
                rt::zeroed!(allocator<Ptr<Node>>)
            )
        );
        // The target Wasm function is statically known when inlining into JS, so
        // embed its permanent WasmCodePointer and implicit_arg as constants
        // instead of reloading them through the in-sandbox SharedFunctionInfo at
        // runtime.
        *args.index_mut(0).m() = self.mcgraph.uint32_constant(call_target.value());
        let implicit_arg = self.graph().new_node_2(
            self.mcgraph
                .common()
                .trusted_heap_constant(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(implicit_arg_handle))),
        );
        self.build_wasm_call(
            vector_of::<_, _, SmallVector<Ptr<Node>, 16>>(args),
            vector_of::<_, _, SmallVector<Ptr<Node>, 1>>(rets),
            implicit_arg,
            frame_state,
        );
        let jsval: Ptr<Node> = if self.wrapper_sig.return_count() == 0 {
            self.undefined_value()
        } else if self.wrapper_sig.return_count() == 1 {
            *rets.index_mut(0)
        } else {
            unreachable!()
        };
        jsval
    }

    #[inline]
    pub unsafe fn build_js_to_wasm_wrapper(
        &self,
        frame_state: Ptr<Node>,
        implicit_arg_handle: Handle_2<TrustedObject>,
        call_target: WasmCodePointer,
    ) {
        let wasm_param_count = self.wrapper_sig.parameter_count() as i32;
        // Build the start and the JS parameter nodes.
        // TODO(saelo): this should probably be a constant with a descriptive name.
        // As far as I understand, it's the number of additional parameters in the
        // JS calling convention. Also there should be a static_assert here that it
        // matches the number of parameters in the JSTrampolineDescriptor?
        // static_assert
        self.start(wasm_param_count.wrapping_add(6) as u32);
        // Create the js_context parameter.
        let js_context =
            self.param(Linkage::get_js_call_context_param_index(wasm_param_count.wrapping_add(1)), c"%context".p());
        if !is_js_compatible_signature(self.wrapper_sig) {
            // Throw a type_error. Use the js_context of the calling javascript
            // function (passed as a parameter), such that the generated code is
            // js_context independent.
            self.build_call_to_runtime_with_context(FunctionId::WasmThrowJSTypeError, js_context, Ptr::null(), 0);
            self.terminate_throw(self.effect(), self.control());
            return;
        }
        let args_count = wasm_param_count.wrapping_add(1); // +1 for wasm_code.
        // Prepare Param() nodes. Param() nodes can only be created once,
        // so we need to use the same nodes along all possible transformation paths.
        rt::object!(
            SmallVector<Ptr<Node>, 16>,
            params = <SmallVector<Ptr<Node>, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(
                args_count as usize,
                rt::zeroed!(allocator<Ptr<Node>>)
            )
        );
        for i in 0..wasm_param_count {
            *params.index_mut(i as usize).m() = self.param(i + 1, Ptr::null()); // Skip the receiver.
        }
        // Convert JS parameters to wasm numbers using the default transformation
        // and build the call.
        rt::object!(
            SmallVector<Ptr<Node>, 16>,
            args = <SmallVector<Ptr<Node>, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(
                args_count as usize,
                rt::zeroed!(allocator<Ptr<Node>>)
            )
        );
        for i in 0..wasm_param_count {
            let mut wasm_param = *params.index_mut(i as usize);
            // For Float32 parameters
            // we set UseInfo::checked_number_or_oddball_as_float64 in
            // simplified-lowering and we need to add here a conversion from Float64
            // to Float32.
            if matches!(self.wrapper_sig.get_param(i as usize).kind(), ValueKind::F32) {
                wasm_param = self.gasm.truncate_float64_to_float32(wasm_param);
            }
            *args.index_mut((i + 1) as usize).m() = wasm_param;
        }
        let jsval: Ptr<Node> = {
            rt::object!(
                SmallVector<Ptr<Node>, 16>,
                t = <SmallVector<Ptr<Node>, 16>>::construct_copy::<{ INLINE_SIZE_16 }>(args)
            );
            self.build_call_and_return(implicit_arg_handle, call_target, t, frame_state)
        };
        self.return_(jsval);
        if contains_int64(self.wrapper_sig) {
            self.lower_int64();
        }
    }
}

impl rt::Destroy for WasmWrapperGraphBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmWrapperGraphBuilder) { WasmWrapperGraphBuilder::destroy(&*this) }
}

pub unsafe fn build_inlined_js_to_wasm_wrapper(
    zone: Ptr<Zone>,
    mcgraph: Ptr<MachineGraph>,
    signature: Ptr<CanonicalSig>,
    isolate: Ptr<Isolate>,
    frame_state: Ptr<Node>,
    implicit_arg: Handle_2<TrustedObject>,
    call_target: WasmCodePointer,
) {
    rt::object!(builder = WasmWrapperGraphBuilder::construct(zone, mcgraph, signature, isolate));
    builder.build_js_to_wasm_wrapper(frame_state, implicit_arg, call_target);
}

/// Returns a TurboshaftCompilationJob object for a JS to Wasm wrapper.
pub unsafe fn new_js_to_wasm_compilation_job(
    isolate: Ptr<Isolate>,
    sig: Ptr<CanonicalSig>,
) -> unique_ptr<OptimizedCompilationJob, default_delete<OptimizedCompilationJob>> {
    let info = WrapperCompilationInfo {
        code_kind: CodeKind::JS_TO_WASM_FUNCTION,
        import_kind: DEFAULT_IMPORT_CALL_KIND,
        expected_arity: 0,
        suspend: Suspend::NoSuspend,
    };
    unique_ptr::<OptimizedCompilationJob, default_delete<OptimizedCompilationJob>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(Pipeline::new_wasm_turboshaft_wrapper_compilation_job(
            isolate,
            sig,
            info,
            WasmExportedFunction::get_debug_name(sig),
            Ptr::to(&mut wasm_assembler_options()),
        ))
        .0,
    ))
}

pub unsafe fn compile_wasm_import_call_wrapper(
    ret: Ptr<WasmCompilationResult>,
    kind: ImportCallKind,
    sig: Ptr<CanonicalSig>,
    expected_arity: i32,
    suspend: Suspend,
) {
    rt::dcheck!(!matches!(kind, ImportCallKind::LinkError));
    rt::dcheck!(!matches!(kind, ImportCallKind::WasmToWasm));
    rt::dcheck!(!matches!(kind, ImportCallKind::ReexportedJSFunction));
    rt::dcheck!(!matches!(kind, ImportCallKind::WasmToJSFastApi));
    let mut start_time = TimeTicks::new();
    if V8_FLAGS.trace_wasm_compilation_times.to_value() {
        start_time = TimeTicks::now();
    }
    // Build a name in the form "wasm-to-js-<kind>-<signature>".
    let max_name_len: usize = 128;
    rt::local!(func_name, [i8; 128]);
    let name_prefix_len = snprintf(
        span::from_value(vector_of_with_size::<i8>(func_name.cast(), max_name_len)),
        c"wasm-to-js-%d-".p(),
        rt::va!(kind as i32),
    );
    print_signature(
        vector_of_with_size::<i8>(func_name.cast(), max_name_len).add(name_prefix_len as usize),
        sig,
        b'-' as i8,
    );
    Pipeline::generate_code_for_wasm_native_stub_from_turboshaft(
        ret,
        sig,
        WrapperCompilationInfo { code_kind: CodeKind::WASM_TO_JS_FUNCTION, import_kind: kind, expected_arity, suspend },
        func_name.cast(),
        Ptr::to(&mut wasm_stub_assembler_options()),
        DirectHandle::new(),
    );
    let _result = rt::guard(ret);
    if V8_FLAGS.trace_wasm_compilation_times.to_value() {
        let time = TimeTicks::now().sub(start_time);
        let codesize = ret.code_desc.body_size();
        rt::object!(t = StdoutStream::construct());
        shl_2(
            shl::<_, 16>(
                shl_2(
                    shl::<_, 8>(
                        shl(shl::<_, 27>(t, Ptr::new(rt::literal(b"Compiled WasmToJS wrapper \0"))), func_name),
                        Ptr::new(rt::literal(b", took \0")),
                    ),
                    time.in_microseconds(),
                ),
                c" μs; codesize ".p().cast(),
            ),
            codesize,
        )
        .cast::<ostream>()
        .shl(Some(endl_plain));
    }
    core::mem::forget(_result);
}

pub unsafe fn compile_wasm_stack_entry_wrapper(ret: Ptr<WasmCompilationResult>, sig: Ptr<CanonicalSig>) {
    let mut start_time = TimeTicks::new();
    if V8_FLAGS.trace_wasm_compilation_times.to_value() {
        start_time = TimeTicks::now();
    }
    // Build a name in the form "wasm-continuation-<signature>".
    rt::local!(func_name, [i8; 128]);
    let name_prefix_len = snprintf(span::from_value(array_vector(func_name)), c"wasm-continuation-".p(), rt::va!());
    print_signature(array_vector(func_name).add(name_prefix_len as usize), sig, b'-' as i8);
    Pipeline::generate_code_for_wasm_native_stub_from_turboshaft(
        ret,
        sig,
        WrapperCompilationInfo {
            code_kind: CodeKind::WASM_STACK_ENTRY,
            import_kind: DEFAULT_IMPORT_CALL_KIND,
            expected_arity: 0,
            suspend: Suspend::NoSuspend,
        },
        func_name.cast(),
        Ptr::to(&mut wasm_stub_assembler_options()),
        DirectHandle::new(),
    );
    let _result = rt::guard(ret);
    if V8_FLAGS.trace_wasm_compilation_times.to_value() {
        let time = TimeTicks::now().sub(start_time);
        let codesize = ret.code_desc.body_size();
        rt::object!(t = StdoutStream::construct());
        shl_2(
            shl::<_, 16>(
                shl_2(
                    shl::<_, 8>(
                        shl(shl::<_, 35>(t, Ptr::new(rt::literal(b"Compiled WasmContinuation wrapper \0"))), func_name),
                        Ptr::new(rt::literal(b", took \0")),
                    ),
                    time.in_microseconds(),
                ),
                c" μs; codesize ".p().cast(),
            ),
            codesize,
        )
        .cast::<ostream>()
        .shl(Some(endl_plain));
    }
    core::mem::forget(_result);
}

/// Compiles a host call wrapper, which allows Wasm to call host functions.
pub unsafe fn compile_wasm_capi_call_wrapper(ret: Ptr<WasmCompilationResult>, sig: Ptr<CanonicalSig>) {
    Pipeline::generate_code_for_wasm_native_stub_from_turboshaft(
        ret,
        sig,
        WrapperCompilationInfo {
            code_kind: CodeKind::WASM_TO_CAPI_FUNCTION,
            import_kind: DEFAULT_IMPORT_CALL_KIND,
            expected_arity: 0,
            suspend: Suspend::NoSuspend,
        },
        c"WasmCapiCall".p(),
        Ptr::to(&mut wasm_stub_assembler_options()),
        DirectHandle::new(),
    );
}

/// Compiles a wrapper to call a Fast API function from Wasm.
pub unsafe fn compile_wasm_js_fast_call_wrapper(
    ret: Ptr<WasmCompilationResult>,
    sig: Ptr<CanonicalSig>,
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
        c"WasmJSFastApiCall".p(),
        Ptr::to(&mut wasm_stub_assembler_options()),
        callable,
    );
}

pub unsafe fn compile_c_wasm_entry(isolate: Ptr<Isolate>, sig: Ptr<CanonicalSig>) -> Handle_2<Code> {
    // DCHECK(!v8_flags.wasm_jitless);
    // Build a name in the form "c-wasm-entry:<params>:<returns>".
    let max_name_len: usize = 128;
    let name_prefix_len: usize = 13;
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
        name_buffer = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(
            rt::operator_new_array(max_name_len * size_of::<i8>()).cast()
        )
    );
    rt::memcpy_inline(
        name_buffer.get().cast::<rt::c_void>(),
        c"c-wasm-entry:".p().cast::<rt::c_void>(),
        name_prefix_len,
    );
    print_signature(vector_of_with_size(name_buffer.get(), max_name_len).add(name_prefix_len), sig, b':' as i8);
    // Run the compilation job synchronously.
    rt::scoped!(unique_ptr<TurboshaftCompilationJob, default_delete<TurboshaftCompilationJob>>, job = Pipeline::new_wasm_turboshaft_wrapper_compilation_job(isolate, sig, WrapperCompilationInfo { code_kind: CodeKind::C_WASM_ENTRY, import_kind: DEFAULT_IMPORT_CALL_KIND, expected_arity: 0, suspend: Suspend::NoSuspend }, UniquePtrArray::new_move(name_buffer.p()), Ptr::to(&mut AssemblerOptions::default(isolate))));
    let _cmp =
        !matches!(job.execute_job(isolate.counters().runtime_call_stats(), Ptr::null()), CompilationJobStatus::FAILED);
    rt::check!(
        _cmp,
        v8_fatal,
        c"job->ExecuteJob(isolate->counters()->runtime_call_stats(), nullptr) != CompilationJob::FAILED"
    );
    let _cmp = !matches!(job.finalize_job(isolate), CompilationJobStatus::FAILED);
    rt::check!(_cmp, v8_fatal, c"job->FinalizeJob(isolate) != CompilationJob::FAILED");
    job.compilation_info().code()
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
        emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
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
        emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
        is_wasm: true,
    }
}
