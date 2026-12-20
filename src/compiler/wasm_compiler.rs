// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-compiler.cc, src/compiler/wasm-compiler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    unique_ptr_AssumptionsJournal, unique_ptr_OptimizedCompilationJob, unique_ptr_i8_array,
};
use crate::lib::__ostream::basic_ostream::{
    endl_i8_char_traits_i8, op_shl_StdoutStream_i32_0, op_shl_StdoutStream_isize_0, op_shl_i8_array_ref,
    op_shl_i8_ptr_ref, op_shl_u32_ref,
};
use crate::lib::__vector::vector::vector_WasmFunction;
use crate::lib::span::__Cr_span_af3c9;
use crate::opaque::{LazyDeoptOnThrowTag, ValidationFlagTag};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{V8_Fatal, base_CmpNEImpl_T_T_425_6be21};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_d423a, base_kInlineSize_d7631};
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{
    base_ArrayVector_T_243_ac2ff, base_VectorOf_T_256_5c07f, base_VectorOf_T_usize_249_a1b3f, base_Vector_02473,
};
use crate::src::codegen::assembler::{AssemblerOptions, builtin_call_jump_mode};
use crate::src::codegen::bailout_reason::{AbortReason, abort_reason};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::compiler::{CompilationJob, OptimizedCompilationJob};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineType, machine_representation, machine_semantic};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::{Signature, SignatureBuilder_d60a};
use crate::src::common::globals::{WasmCodePointer, branch_hint, kMinParameterIndex};
use crate::src::compiler::common_operator::{CommonOperatorBuilder, branch_semantics};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::diamond::Diamond;
use crate::src::compiler::graph_assembler::GraphAssembler;
use crate::src::compiler::int64_lowering::Int64Lowering;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turboshaft::wasm_turboshaft_compiler::TurboshaftCompilationJob;
use crate::src::compiler::wasm_compiler_definitions::{GetWasmCallDescriptor_CanonicalValueType, kWasmIndirectFunction};
use crate::src::compiler::wasm_graph_assembler::WasmGraphAssembler;
use crate::src::compiler::wasm_inlining_into_js::WasmIntoJSInliner;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::counters::Counters;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::compilation_environment::{CompilationState, WireBytesStorage};
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_compiler::{WasmCompilationResult, kAlreadyValidated};
use crate::src::wasm::module_instantiate::{
    ImportCallKind, Suspend, WrapperCompilationInfo, import_call_kind, kDefaultImportCallKind, kNoSuspend,
};
use crate::src::wasm::value_type::{CanonicalSig, CanonicalValueType, ValueType, kF32, kWasmI64};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::PrintSignature;
use crate::src::wasm::wasm_objects::WasmExportedFunction;
use crate::src::wasm::wasm_opcodes::IsJSCompatibleSignature;
use crate::src::zone::zone::Zone;

pub unsafe fn ContainsInt64(sig: *const CanonicalSig) -> bool {
    let range_1 = Signature::<CanonicalValueType>::all(sig as *const Signature<CanonicalValueType>);
    for type_ in rt::values(range_1.begin(), range_1.end()) {
        if kWasmI64.op_eq_CanonicalValueType(type_) {
            return true;
        }
    }
    false
}

pub unsafe fn TryWasmInlining(
    fct_index: i32,
    native_module: *mut NativeModule,
    inlining_id: i32,
    mcgraph: *mut MachineGraph,
    spt: *mut SourcePositionTable,
) -> bool {
    let module = NativeModule::module(native_module);
    let inlinee = vector_WasmFunction::op_index_const(&raw const (*module).functions, fct_index as usize);
    // TODO(mliedtke): What would be a proper maximum size?
    let kMaxWasmInlineeSize: u32 = 30;
    if (*inlinee).code.length() > kMaxWasmInlineeSize {
        if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_i8_array_ref::<StdoutStream, 2>(
                    op_shl_i8_array_ref::<StdoutStream, 2>(
                        op_shl_u32_ref::<StdoutStream>(
                            op_shl_i8_array_ref::<StdoutStream, 4>(
                                op_shl_u32_ref::<StdoutStream>(
                                    op_shl_i8_array_ref::<StdoutStream, 64>(
                                        t_1.live(),
                                        rt::literal(
                                            b"- not inlining: function body is larger than max inlinee size (\0",
                                        ),
                                    ),
                                    (*inlinee).code.length(),
                                ),
                                rt::literal(b" > \0"),
                            ),
                            kMaxWasmInlineeSize,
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
        if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t_2, StdoutStream);
                StdoutStream::ctor(t_2.p());
                op_shl_i8_array_ref::<StdoutStream, 2>(
                    op_shl_i8_array_ref::<StdoutStream, 37>(
                        t_2.live(),
                        rt::literal(b"- not inlining: function is imported\0"),
                    ),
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
        if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t_3, StdoutStream);
                StdoutStream::ctor(t_3.p());
                op_shl_i8_array_ref::<StdoutStream, 2>(
                    op_shl_i8_array_ref::<StdoutStream, 58>(
                        t_3.live(),
                        rt::literal(b"- not inlining: module uses experimental 'shared' feature\0"),
                    ),
                    rt::literal(b"\n\0"),
                );
            }
        }
        return false;
    }
    let bytes = NativeModule::wire_bytes(native_module)
        .SubVector((*inlinee).code.offset() as usize, (*inlinee).code.end_offset() as usize);
    let inlinee_body = FunctionBody::new((*inlinee).sig, (*inlinee).code.offset(), bytes.begin(), bytes.end());
    let result = WasmIntoJSInliner::TryInlining(
        TFGraph::zone(MachineGraph::graph(mcgraph)),
        module,
        mcgraph,
        &raw const inlinee_body,
        bytes,
        spt,
        inlining_id,
    );
    if (*v8_flags.p()).trace_turbo_inlining.to_bool() {
        {
            rt::temp!(t_4, StdoutStream);
            StdoutStream::ctor(t_4.p());
            op_shl_i8_array_ref::<StdoutStream, 2>(
                op_shl_i8_ptr_ref::<StdoutStream>(
                    t_4.live(),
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

pub unsafe fn CreateMachineSignature_CanonicalValueType(
    zone: *mut Zone,
    sig: *const Signature<CanonicalValueType>,
    origin: CallOrigin,
) -> *mut Signature<u8> {
    let mut builder = SignatureBuilder_d60a::internal_new_Zone_Zone_ptr_usize_usize_24_466b9(
        zone,
        Signature::<CanonicalValueType>::return_count(sig),
        Signature::<CanonicalValueType>::parameter_count(sig),
    );
    let range_1 = Signature::<CanonicalValueType>::returns(sig);
    for ret_ in rt::values(range_1.begin(), range_1.end()) {
        if origin == kCalledFromJS {
            SignatureBuilder_d60a::AddReturn(&raw mut builder, machine_representation::kTagged);
        } else {
            SignatureBuilder_d60a::AddReturn(&raw mut builder, ret_.base.machine_representation());
        }
    }
    let range_2 = Signature::<CanonicalValueType>::parameters(sig);
    for param in rt::values(range_2.begin(), range_2.end()) {
        if origin == kCalledFromJS {
            // Parameters coming from JavaScript are always tagged values. Especially
            // when the signature says that it's an I64 value, then a BigInt object is
            // provided by JavaScript, and not two 32-bit parameters.
            SignatureBuilder_d60a::AddParam(&raw mut builder, machine_representation::kTagged);
        } else {
            SignatureBuilder_d60a::AddParam(&raw mut builder, param.base.machine_representation());
        }
    }
    SignatureBuilder_d60a::Get(&raw const builder)
}

pub unsafe fn CreateMachineSignature_ValueType(
    zone: *mut Zone,
    sig: *const Signature<ValueType>,
    origin: CallOrigin,
) -> *mut Signature<u8> {
    let mut builder = SignatureBuilder_d60a::internal_new_Zone_Zone_ptr_usize_usize_24_466b9(
        zone,
        Signature::<ValueType>::return_count(sig),
        Signature::<ValueType>::parameter_count(sig),
    );
    let range_1 = Signature::<ValueType>::returns(sig);
    for ret_ in rt::values(range_1.begin(), range_1.end()) {
        if origin == kCalledFromJS {
            SignatureBuilder_d60a::AddReturn(&raw mut builder, machine_representation::kTagged);
        } else {
            SignatureBuilder_d60a::AddReturn(&raw mut builder, ret_.base.machine_representation());
        }
    }
    let range_2 = Signature::<ValueType>::parameters(sig);
    for param in rt::values(range_2.begin(), range_2.end()) {
        if origin == kCalledFromJS {
            // Parameters coming from JavaScript are always tagged values. Especially
            // when the signature says that it's an I64 value, then a BigInt object is
            // provided by JavaScript, and not two 32-bit parameters.
            SignatureBuilder_d60a::AddParam(&raw mut builder, machine_representation::kTagged);
        } else {
            SignatureBuilder_d60a::AddParam(&raw mut builder, param.base.machine_representation());
        }
    }
    SignatureBuilder_d60a::Get(&raw const builder)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperGraphBuilder {
    pub gasm_: WasmGraphAssembler,
    pub zone_: *mut Zone,
    pub mcgraph_: *mut MachineGraph,
    pub parameters_: *mut *mut Node,
    pub wrapper_sig_: *const CanonicalSig,
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for WasmWrapperGraphBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmWrapperGraphBuilder) { WasmWrapperGraphBuilder::dtor(this) }
}

impl WasmWrapperGraphBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmGraphAssembler::dtor(&raw mut (*this).gasm_); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        mcgraph: *mut MachineGraph,
        wrapper_sig: *const CanonicalSig,
        isolate: *mut Isolate,
    ) {
        WasmGraphAssembler::ctor(&raw mut (*this).gasm_, mcgraph, zone);
        (*this).zone_ = zone;
        (*this).mcgraph_ = mcgraph;
        (*this).parameters_ = std::ptr::null_mut::<*mut Node>();
        (*this).wrapper_sig_ = wrapper_sig;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn Start(this: *mut Self, params: u32) {
        let start = TFGraph::NewNode(
            Self::graph(this),
            CommonOperatorBuilder::Start(MachineGraph::common((*this).mcgraph_), params as i32),
        );
        TFGraph::SetStart(Self::graph(this), start);
        Self::SetEffectControl(this, start);
        // Initialize parameter nodes.
        (*this).parameters_ = Zone::internal_AllocateArray_usize_115_76b27::<*mut Node>((*this).zone_, params as usize);
        for i in 0..params {
            *(*this).parameters_.offset(i as isize) = std::ptr::null_mut::<Node>();
        }
        // Initialize closure check.
        let param = Self::Param(this, Linkage::kJSCallClosureParamIndex, c"%closure".as_ptr());
        if FlagValues::debug_code.to_bool() {
            Self::Assert(
                this,
                WasmGraphAssembler::HasInstanceTypeInRange(
                    &raw mut (*this).gasm_,
                    param,
                    instance_types::FIRST_JS_FUNCTION_TYPE,
                    instance_types::LAST_JS_FUNCTION_TYPE,
                ),
                abort_reason::kUnexpectedInstanceType,
            );
        }
        TFGraph::SetEnd(
            Self::graph(this),
            TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::End(MachineGraph::common((*this).mcgraph_), 0)),
        );
    }

    #[inline]
    pub unsafe fn Param(this: *mut Self, index: i32, debug_name: *const i8) -> *mut Node {
        // Turbofan allows negative parameter indices.
        let array_index = index.wrapping_sub(kMinParameterIndex);
        if (*(*this).parameters_.offset(array_index as isize)).is_null() {
            *(*this).parameters_.offset(array_index as isize) = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::Parameter(MachineGraph::common((*this).mcgraph_), index, debug_name),
                TFGraph::start(Self::graph(this)),
            );
        }
        *(*this).parameters_.offset(array_index as isize)
    }

    #[inline]
    pub unsafe fn TerminateThrow(this: *mut Self, effect: *mut Node, control: *mut Node) {
        let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Throw(MachineGraph::common((*this).mcgraph_)),
            effect,
            control,
        );
        WasmGraphAssembler::MergeControlToEnd(&raw mut (*this).gasm_, terminate);
        GraphAssembler::InitializeEffectControl(
            &raw mut (*this).gasm_.base,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
    }

    #[inline]
    pub unsafe fn NoContextConstant(this: *mut Self) -> *mut Node { MachineGraph::IntPtrConstant((*this).mcgraph_, 0) }

    #[inline]
    pub unsafe fn BuildLoadIsolateRoot(this: *mut Self) -> *mut Node {
        MachineGraph::IntPtrConstant((*this).mcgraph_, Isolate::isolate_root((*this).isolate_) as isize)
    }

    #[inline]
    pub unsafe fn Int32Constant(this: *mut Self, value: i32) -> *mut Node {
        MachineGraph::Int32Constant((*this).mcgraph_, value)
    }

    #[inline]
    pub unsafe fn UndefinedValue(this: *mut Self) -> *mut Node {
        TFGraph::NewNode(
            Self::graph(this),
            CommonOperatorBuilder::HeapConstant(
                MachineGraph::common((*this).mcgraph_),
                &Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                )),
            ),
        )
    }

    #[inline]
    pub unsafe fn Return(this: *mut Self, val: *mut Node) -> *mut Node {
        let mut buf: [*mut Node; 4] = [Self::Int32Constant(this, 0), val, Self::effect(this), Self::control(this)];
        let ret_ = TFGraph::NewNode_i32(
            Self::graph(this),
            CommonOperatorBuilder::Return(MachineGraph::common((*this).mcgraph_), 1),
            4,
            &raw mut buf as *const *mut Node,
            false,
        );
        WasmGraphAssembler::MergeControlToEnd(&raw mut (*this).gasm_, ret_);
        ret_
    }

    #[inline]
    pub unsafe fn effect(this: *mut Self) -> *mut Node {
        GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr()
    }

    #[inline]
    pub unsafe fn control(this: *mut Self) -> *mut Node {
        GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr()
    }

    #[inline]
    pub unsafe fn SetEffect(this: *mut Self, node: *mut Node) -> *mut Node {
        Self::SetEffectControl_Node_ptr(this, node, Self::control(this));
        node
    }

    #[inline]
    pub unsafe fn SetControl(this: *mut Self, node: *mut Node) -> *mut Node {
        Self::SetEffectControl_Node_ptr(this, Self::effect(this), node);
        node
    }

    #[inline]
    pub unsafe fn SetEffectControl_Node_ptr(this: *mut Self, effect: *mut Node, control: *mut Node) {
        GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect, control);
    }

    #[inline]
    pub unsafe fn SetEffectControl(this: *mut Self, effect_and_control: *mut Node) -> *mut Node {
        Self::SetEffectControl_Node_ptr(this, effect_and_control, effect_and_control);
        effect_and_control
    }

    #[inline]
    pub unsafe fn BuildCallNode(
        this: *mut Self,
        param_count: usize,
        args: base_Vector_02473<*mut Node>,
        implicit_first_arg: *mut Node,
        op: *const Operator,
        frame_state: *mut Node,
    ) -> *mut Node {
        let has_frame_state = if !frame_state.is_null() { 1i32 } else { 0i32 } as usize;
        let extra: usize = 3; // instance_node, effect, and control.
        let count: usize = 1usize.wrapping_add(param_count).wrapping_add(extra).wrapping_add(has_frame_state);
        // Reallocate the buffer to make space for extra inputs.
        rt::local!(inputs, base_SmallVector_fb147<*mut Node, 19>);
        <base_SmallVector_fb147<*mut Node, 19>>::ctor_usize_T::<
            { <base_SmallVector_fb147<*mut Node, 19>>::base_kInlineSize_246c4 },
        >(inputs, count, rt::zeroed!(allocator<*mut Node>));
        let _inputs = rt::guard(inputs);
        // Make room for the first argument at index 1, just after code.
        *<base_SmallVector_fb147<*mut Node, 19>>::op_index(inputs, 0) = *args.op_index(0); // code
        *<base_SmallVector_fb147<*mut Node, 19>>::op_index(inputs, 1) = implicit_first_arg;
        if param_count > 0 {
            rt::memcpy(
                <base_SmallVector_fb147<*mut Node, 19>>::op_index(inputs, 2) as *mut rt::c_void,
                args.op_index(1) as *const rt::c_void,
                param_count.wrapping_mul(size_of::<*mut Node>()),
            );
        }
        // Add effect and control inputs.
        if has_frame_state != 0 {
            *<base_SmallVector_fb147<*mut Node, 19>>::op_index(inputs, param_count.wrapping_add(2)) = frame_state;
        }
        *<base_SmallVector_fb147<*mut Node, 19>>::op_index(
            inputs,
            param_count.wrapping_add(has_frame_state).wrapping_add(2),
        ) = Self::effect(this);
        *<base_SmallVector_fb147<*mut Node, 19>>::op_index(
            inputs,
            param_count.wrapping_add(has_frame_state).wrapping_add(3),
        ) = Self::control(this);
        let call = TFGraph::NewNode_i32(
            Self::graph(this),
            op,
            count as i32,
            <base_SmallVector_fb147<*mut Node, 19>>::begin(inputs),
            false,
        );
        // Return calls have no effect output. Other calls are the new effect node.
        if Operator::EffectOutputCount(op) > 0 {
            Self::SetEffect(this, call);
        }
        call
    }

    #[inline]
    pub unsafe fn BuildWasmCall(
        this: *mut Self,
        args: base_Vector_02473<*mut Node>,
        rets: base_Vector_02473<*mut Node>,
        implicit_first_arg: *mut Node,
        frame_state: *mut Node,
    ) {
        let call_descriptor = GetWasmCallDescriptor_CanonicalValueType(
            MachineGraph::zone((*this).mcgraph_),
            (*this).wrapper_sig_ as *const Signature<CanonicalValueType>,
            kWasmIndirectFunction,
            !frame_state.is_null(),
        );
        let op = CommonOperatorBuilder::Call(MachineGraph::common((*this).mcgraph_), call_descriptor);
        let call = Self::BuildCallNode(
            this,
            Signature::<CanonicalValueType>::parameter_count(
                (*this).wrapper_sig_ as *const Signature<CanonicalValueType>,
            ),
            args,
            implicit_first_arg,
            op,
            frame_state,
        );
        // TODO(manoskouk): These assume the call has control and effect outputs.
        Self::SetEffectControl(this, call);
        let ret_count =
            Signature::<CanonicalValueType>::return_count((*this).wrapper_sig_ as *const Signature<CanonicalValueType>);
        if ret_count == 0 {
            // No return value.
            return;
        }
        if ret_count == 1 {
            // Only a single return value.
            *rets.op_index(0) = call;
        } else {
            // Create projections for all return values.
            for i in 0..ret_count {
                *rets.op_index(i) = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Projection(MachineGraph::common((*this).mcgraph_), i),
                    call,
                    TFGraph::start(Self::graph(this)),
                );
            }
        }
    }

    /// Only call this function for code which is not reused across instantiations,
    /// as we do not patch the embedded js_context.
    #[inline]
    pub unsafe fn BuildCallToRuntimeWithContext(
        this: *mut Self,
        f: Runtime_FunctionId,
        js_context: *mut Node,
        parameters: *mut *mut Node,
        parameter_count: i32,
    ) -> *mut Node {
        let fun = Runtime::FunctionForId(f);
        let call_descriptor = Linkage::GetRuntimeCallDescriptor(
            MachineGraph::zone((*this).mcgraph_),
            f,
            (*fun).nargs as i32,
            <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
            <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        // The CEntryStub is loaded from the IsolateRoot so that generated code is
        // Isolate independent. At the moment this is only done for CEntryStub(1).
        let isolate_root = Self::BuildLoadIsolateRoot(this);
        let centry_id = builtin::WasmCEntry;
        let builtin_slot_offset = IsolateData::BuiltinSlotOffset(centry_id);
        let centry_stub = GraphAssembler::Load(
            &raw mut (*this).gasm_.base,
            MachineType::Pointer(),
            isolate_root,
            builtin_slot_offset,
        );
        // TODO(titzer): allow arbitrary number of runtime arguments
        // At the moment we only allow 5 parameters. If more parameters are needed,
        // increase this constant accordingly.
        rt::local!(
            inputs,
            [*mut Node; (WasmWrapperGraphBuilder_BuildCallToRuntimeWithContext_kMaxParams + 6) as usize]
        );
        let mut count: i32 = 0;
        let v_1 = count;
        count = v_1.wrapping_add(1);
        *(inputs as *mut *mut Node).offset(v_1 as isize) = centry_stub;
        for i in 0..parameter_count {
            let v_2 = count;
            count = v_2.wrapping_add(1);
            *(inputs as *mut *mut Node).offset(v_2 as isize) = *parameters.offset(i as isize);
        }
        *(inputs as *mut *mut Node).offset({
            let v_3 = count;
            count = v_3.wrapping_add(1);
            v_3
        } as isize) = MachineGraph::ExternalConstant_ExternalReference((*this).mcgraph_, ExternalReference::Create(f)); // ref
        *(inputs as *mut *mut Node).offset({
            let v_4 = count;
            count = v_4.wrapping_add(1);
            v_4
        } as isize) = Self::Int32Constant(this, (*fun).nargs as i32); // arity
        let v_5 = count;
        count = v_5.wrapping_add(1);
        *(inputs as *mut *mut Node).offset(v_5 as isize) = js_context; // js_context
        let v_6 = count;
        count = v_6.wrapping_add(1);
        *(inputs as *mut *mut Node).offset(v_6 as isize) = Self::effect(this);
        let v_7 = count;
        count = v_7.wrapping_add(1);
        *(inputs as *mut *mut Node).offset(v_7 as isize) = Self::control(this);
        GraphAssembler::Call_CallDescriptor_ptr(
            &raw mut (*this).gasm_.base,
            call_descriptor,
            count,
            inputs as *mut *mut Node,
        )
        .to_Node_ptr()
    }
}

/// TODO(titzer): allow arbitrary number of runtime arguments
/// At the moment we only allow 5 parameters. If more parameters are needed,
/// increase this constant accordingly.
pub const WasmWrapperGraphBuilder_BuildCallToRuntimeWithContext_kMaxParams: i32 = 5;

impl WasmWrapperGraphBuilder {
    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { MachineGraph::graph((*this).mcgraph_) }

    #[inline]
    pub unsafe fn LowerInt64(this: *mut Self) {
        if MachineOperatorBuilder::Is64(MachineGraph::machine((*this).mcgraph_)) {
            return;
        }
        Int64Lowering::new(
            MachineGraph::graph((*this).mcgraph_),
            MachineGraph::machine((*this).mcgraph_),
            MachineGraph::common((*this).mcgraph_),
            WasmGraphAssembler::simplified(&raw mut (*this).gasm_),
            MachineGraph::zone((*this).mcgraph_),
            CreateMachineSignature_CanonicalValueType(
                MachineGraph::zone((*this).mcgraph_),
                (*this).wrapper_sig_ as *const Signature<CanonicalValueType>,
                kCalledFromJS,
            ),
        );
    }

    #[inline]
    pub unsafe fn Assert(this: *mut Self, condition: *mut Node, abort_reason: AbortReason) {
        if !FlagValues::debug_code.to_bool() {
            return;
        }
        let mut check = Diamond::new(
            Self::graph(this),
            MachineGraph::common((*this).mcgraph_),
            condition,
            branch_hint::kTrue,
            branch_semantics::kUnspecified,
        );
        Diamond::Chain(&raw mut check, Self::control(this));
        Self::SetControl(this, check.if_false);
        let mut message_id = WasmGraphAssembler::NumberConstant(&raw mut (*this).gasm_, abort_reason as i32 as f64);
        let old_effect = Self::effect(this);
        let call = Self::BuildCallToRuntimeWithContext(
            this,
            Runtime::kAbort,
            Self::NoContextConstant(this),
            &raw mut message_id,
            1,
        );
        Node::ReplaceInput(check.merge, 1, call);
        Self::SetEffectControl_Node_ptr(
            this,
            Diamond::EffectPhi(&raw mut check, old_effect, Self::effect(this)),
            check.merge,
        );
    }

    #[inline]
    pub unsafe fn BuildCallAndReturn(
        this: *mut Self,
        implicit_arg_handle: Handle<TrustedObject>,
        call_target: WasmCodePointer,
        args: *mut base_SmallVector_fb147<*mut Node, 16>,
        frame_state: *mut Node,
    ) -> *mut Node {
        let rets_count =
            Signature::<CanonicalValueType>::return_count((*this).wrapper_sig_ as *const Signature<CanonicalValueType>)
                as i32;
        rt::local!(rets, base_SmallVector_fb147<*mut Node, 1>);
        <base_SmallVector_fb147<*mut Node, 1>>::ctor_usize_T::<{ base_kInlineSize_d423a }>(
            rets,
            rets_count as usize,
            rt::zeroed!(allocator<*mut Node>),
        );
        let _rets = rt::guard(rets);
        // The target Wasm function is statically known when inlining into JS, so
        // embed its permanent WasmCodePointer and implicit_arg as constants
        // instead of reloading them through the in-sandbox SharedFunctionInfo at
        // runtime.
        *<base_SmallVector_fb147<*mut Node, 16>>::op_index(args, 0) =
            MachineGraph::Uint32Constant((*this).mcgraph_, call_target.value());
        let implicit_arg = TFGraph::NewNode(
            Self::graph(this),
            CommonOperatorBuilder::TrustedHeapConstant(
                MachineGraph::common((*this).mcgraph_),
                &Handle::<HeapObject>::new_T_172::<TrustedObject>(implicit_arg_handle),
            ),
        );
        Self::BuildWasmCall(
            this,
            base_VectorOf_T_256_5c07f::<*mut Node, 16>(args),
            base_VectorOf_T_256_5c07f::<*mut Node, 1>(rets),
            implicit_arg,
            frame_state,
        );
        let jsval: *mut Node = if Signature::<CanonicalValueType>::return_count(
            (*this).wrapper_sig_ as *const Signature<CanonicalValueType>,
        ) == 0
        {
            Self::UndefinedValue(this)
        } else if Signature::<CanonicalValueType>::return_count(
            (*this).wrapper_sig_ as *const Signature<CanonicalValueType>,
        ) == 1
        {
            *<base_SmallVector_fb147<*mut Node, 1>>::op_index(rets, 0)
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code")
        };
        jsval
    }

    #[inline]
    pub unsafe fn BuildJSToWasmWrapper(
        this: *mut Self,
        frame_state: *mut Node,
        implicit_arg_handle: Handle<TrustedObject>,
        call_target: WasmCodePointer,
    ) {
        let wasm_param_count = Signature::<CanonicalValueType>::parameter_count(
            (*this).wrapper_sig_ as *const Signature<CanonicalValueType>,
        ) as i32;
        // Build the start and the JS parameter nodes.
        // TODO(saelo): this should probably be a constant with a descriptive name.
        // As far as I understand, it's the number of additional parameters in the
        // JS calling convention. Also there should be a static_assert here that it
        // matches the number of parameters in the JSTrampolineDescriptor?
        // static_assert
        Self::Start(this, wasm_param_count.wrapping_add(6) as u32);
        // Create the js_context parameter.
        let js_context = Self::Param(
            this,
            Linkage::GetJSCallContextParamIndex(wasm_param_count.wrapping_add(1)),
            c"%context".as_ptr(),
        );
        if !IsJSCompatibleSignature((*this).wrapper_sig_) {
            // Throw a TypeError. Use the js_context of the calling javascript
            // function (passed as a parameter), such that the generated code is
            // js_context independent.
            Self::BuildCallToRuntimeWithContext(
                this,
                Runtime::kWasmThrowJSTypeError,
                js_context,
                std::ptr::null_mut::<*mut Node>(),
                0,
            );
            Self::TerminateThrow(this, Self::effect(this), Self::control(this));
            return;
        }
        let args_count = wasm_param_count.wrapping_add(1); // +1 for wasm_code.
        // Prepare Param() nodes. Param() nodes can only be created once,
        // so we need to use the same nodes along all possible transformation paths.
        rt::local!(params, base_SmallVector_fb147<*mut Node, 16>);
        <base_SmallVector_fb147<*mut Node, 16>>::ctor_usize_T::<{ base_kInlineSize_d7631 }>(
            params,
            args_count as usize,
            rt::zeroed!(allocator<*mut Node>),
        );
        let _params = rt::guard(params);
        for i in 0..wasm_param_count {
            *<base_SmallVector_fb147<*mut Node, 16>>::op_index(params, i as usize) =
                Self::Param(this, i + 1, std::ptr::null::<i8>()); // Skip the receiver.
        }
        // Convert JS parameters to wasm numbers using the default transformation
        // and build the call.
        rt::local!(args, base_SmallVector_fb147<*mut Node, 16>);
        <base_SmallVector_fb147<*mut Node, 16>>::ctor_usize_T::<{ base_kInlineSize_d7631 }>(
            args,
            args_count as usize,
            rt::zeroed!(allocator<*mut Node>),
        );
        let _args = rt::guard(args);
        for i in 0..wasm_param_count {
            let mut wasm_param = *<base_SmallVector_fb147<*mut Node, 16>>::op_index(params, i as usize);
            // For Float32 parameters
            // we set UseInfo::CheckedNumberOrOddballAsFloat64 in
            // simplified-lowering and we need to add here a conversion from Float64
            // to Float32.
            if Signature::<CanonicalValueType>::GetParam(
                (*this).wrapper_sig_ as *const Signature<CanonicalValueType>,
                i as usize,
            )
            .base
            .kind()
                == kF32
            {
                wasm_param = GraphAssembler::TruncateFloat64ToFloat32(&raw mut (*this).gasm_.base, wasm_param);
            }
            *<base_SmallVector_fb147<*mut Node, 16>>::op_index(args, (i + 1) as usize) = wasm_param;
        }
        let jsval: *mut Node = {
            rt::temp!(t_1, base_SmallVector_fb147<*mut Node, 16>);
            <base_SmallVector_fb147<*mut Node, 16>>::base_ctor_T_2eba1::<{ base_kInlineSize_d7631 }>(t_1.p(), args);
            Self::BuildCallAndReturn(this, implicit_arg_handle, call_target, t_1.live(), frame_state)
        };
        Self::Return(this, jsval);
        if ContainsInt64((*this).wrapper_sig_) {
            Self::LowerInt64(this);
        }
    }
}

pub unsafe fn BuildInlinedJSToWasmWrapper(
    zone: *mut Zone,
    mcgraph: *mut MachineGraph,
    signature: *const CanonicalSig,
    isolate: *mut Isolate,
    frame_state: *mut Node,
    implicit_arg: Handle<TrustedObject>,
    call_target: WasmCodePointer,
) {
    rt::local!(builder, WasmWrapperGraphBuilder);
    WasmWrapperGraphBuilder::ctor(builder, zone, mcgraph, signature, isolate);
    let _builder = rt::guard(builder);
    WasmWrapperGraphBuilder::BuildJSToWasmWrapper(builder, frame_state, implicit_arg, call_target);
}

/// Returns a TurboshaftCompilationJob object for a JS to Wasm wrapper.
pub unsafe fn NewJSToWasmCompilationJob(
    isolate: *mut Isolate,
    sig: *const CanonicalSig,
) -> unique_ptr_OptimizedCompilationJob {
    let info = WrapperCompilationInfo {
        code_kind: code_kind::JS_TO_WASM_FUNCTION,
        import_kind: kDefaultImportCallKind,
        expected_arity: 0,
        suspend: kNoSuspend,
    };
    unique_ptr_OptimizedCompilationJob::__Cr_new_T_192_5224d::<TurboshaftCompilationJob>(
        &mut rt::scoped(Pipeline::NewWasmTurboshaftWrapperCompilationJob(
            isolate,
            sig,
            info,
            WasmExportedFunction::GetDebugName(sig),
            &WasmAssemblerOptions(),
        ))
        .0,
    )
}

pub unsafe fn CompileWasmImportCallWrapper(
    ret: *mut WasmCompilationResult,
    kind: ImportCallKind,
    sig: *const CanonicalSig,
    expected_arity: i32,
    suspend: Suspend,
) {
    let mut start_time = TimeTicks::new();
    if (*v8_flags.p()).trace_wasm_compilation_times.to_bool() {
        start_time = TimeTicks::Now();
    }
    // Build a name in the form "wasm-to-js-<kind>-<signature>".
    let kMaxNameLen: usize = 128;
    rt::local!(func_name, [i8; 128]);
    let name_prefix_len = SNPrintF(
        <__Cr_span_af3c9<i8>>::__Cr_new_T_465_20c53(base_VectorOf_T_usize_249_a1b3f::<i8>(
            func_name as *mut i8,
            kMaxNameLen,
        )),
        c"wasm-to-js-%d-".as_ptr(),
        rt::va!(kind as i32),
    );
    PrintSignature(
        base_VectorOf_T_usize_249_a1b3f::<i8>(func_name as *mut i8, kMaxNameLen).op_add(name_prefix_len as usize),
        sig,
        b'-' as i8,
    );
    Pipeline::GenerateCodeForWasmNativeStubFromTurboshaft(
        ret,
        sig,
        WrapperCompilationInfo {
            code_kind: code_kind::WASM_TO_JS_FUNCTION,
            import_kind: kind,
            expected_arity,
            suspend,
        },
        func_name as *const i8,
        &WasmStubAssemblerOptions(),
        DirectHandle::<JSReceiver>::new(),
    );
    let _result = rt::guard(ret);
    if (*v8_flags.p()).trace_wasm_compilation_times.to_bool() {
        let time = TimeTicks::Now().base.op_sub_TimeTicks(start_time);
        let codesize = CodeDesc::body_size(&raw const (*ret).code_desc);
        {
            rt::temp!(t_1, StdoutStream);
            StdoutStream::ctor(t_1.p());
            ostream::__Cr_op_shl_fn_54236(
                op_shl_StdoutStream_i32_0(
                    op_shl_i8_array_ref::<StdoutStream, 16>(
                        op_shl_StdoutStream_isize_0(
                            op_shl_i8_array_ref::<StdoutStream, 8>(
                                op_shl_i8_array_ref::<StdoutStream, 128>(
                                    op_shl_i8_array_ref::<StdoutStream, 27>(
                                        t_1.live(),
                                        rt::literal(b"Compiled WasmToJS wrapper \0"),
                                    ),
                                    func_name,
                                ),
                                rt::literal(b", took \0"),
                            ),
                            TimeDelta::InMicroseconds(&raw const time),
                        ),
                        c" μs; codesize ".as_ptr() as *const [i8; 16],
                    ),
                    codesize,
                ) as *mut ostream,
                Some(endl_i8_char_traits_i8),
            );
        }
    }
    core::mem::forget(_result);
}

pub unsafe fn CompileWasmStackEntryWrapper(ret: *mut WasmCompilationResult, sig: *const CanonicalSig) {
    let mut start_time = TimeTicks::new();
    if (*v8_flags.p()).trace_wasm_compilation_times.to_bool() {
        start_time = TimeTicks::Now();
    }
    // Build a name in the form "wasm-continuation-<signature>".
    rt::local!(func_name, [i8; 128]);
    let name_prefix_len = SNPrintF(
        <__Cr_span_af3c9<i8>>::__Cr_new_T_465_20c53(base_ArrayVector_T_243_ac2ff::<i8, 128>(func_name)),
        c"wasm-continuation-".as_ptr(),
        rt::va!(),
    );
    PrintSignature(
        base_ArrayVector_T_243_ac2ff::<i8, 128>(func_name).op_add(name_prefix_len as usize),
        sig,
        b'-' as i8,
    );
    Pipeline::GenerateCodeForWasmNativeStubFromTurboshaft(
        ret,
        sig,
        WrapperCompilationInfo {
            code_kind: code_kind::WASM_STACK_ENTRY,
            import_kind: kDefaultImportCallKind,
            expected_arity: 0,
            suspend: kNoSuspend,
        },
        func_name as *const i8,
        &WasmStubAssemblerOptions(),
        DirectHandle::<JSReceiver>::new(),
    );
    let _result = rt::guard(ret);
    if (*v8_flags.p()).trace_wasm_compilation_times.to_bool() {
        let time = TimeTicks::Now().base.op_sub_TimeTicks(start_time);
        let codesize = CodeDesc::body_size(&raw const (*ret).code_desc);
        {
            rt::temp!(t_1, StdoutStream);
            StdoutStream::ctor(t_1.p());
            ostream::__Cr_op_shl_fn_54236(
                op_shl_StdoutStream_i32_0(
                    op_shl_i8_array_ref::<StdoutStream, 16>(
                        op_shl_StdoutStream_isize_0(
                            op_shl_i8_array_ref::<StdoutStream, 8>(
                                op_shl_i8_array_ref::<StdoutStream, 128>(
                                    op_shl_i8_array_ref::<StdoutStream, 35>(
                                        t_1.live(),
                                        rt::literal(b"Compiled WasmContinuation wrapper \0"),
                                    ),
                                    func_name,
                                ),
                                rt::literal(b", took \0"),
                            ),
                            TimeDelta::InMicroseconds(&raw const time),
                        ),
                        c" μs; codesize ".as_ptr() as *const [i8; 16],
                    ),
                    codesize,
                ) as *mut ostream,
                Some(endl_i8_char_traits_i8),
            );
        }
    }
    core::mem::forget(_result);
}

/// Compiles a host call wrapper, which allows Wasm to call host functions.
pub unsafe fn CompileWasmCapiCallWrapper(ret: *mut WasmCompilationResult, sig: *const CanonicalSig) {
    Pipeline::GenerateCodeForWasmNativeStubFromTurboshaft(
        ret,
        sig,
        WrapperCompilationInfo {
            code_kind: code_kind::WASM_TO_CAPI_FUNCTION,
            import_kind: kDefaultImportCallKind,
            expected_arity: 0,
            suspend: kNoSuspend,
        },
        c"WasmCapiCall".as_ptr(),
        &WasmStubAssemblerOptions(),
        DirectHandle::<JSReceiver>::new(),
    );
}

/// Compiles a wrapper to call a Fast API function from Wasm.
pub unsafe fn CompileWasmJSFastCallWrapper(
    ret: *mut WasmCompilationResult,
    sig: *const CanonicalSig,
    callable: DirectHandle<JSReceiver>,
) {
    Pipeline::GenerateCodeForWasmNativeStubFromTurboshaft(
        ret,
        sig,
        WrapperCompilationInfo {
            code_kind: code_kind::WASM_TO_JS_FUNCTION,
            import_kind: import_call_kind::kWasmToJSFastApi,
            expected_arity: 0,
            suspend: kNoSuspend,
        },
        c"WasmJSFastApiCall".as_ptr(),
        &WasmStubAssemblerOptions(),
        callable,
    );
}

pub unsafe fn CompileCWasmEntry(isolate: *mut Isolate, sig: *const CanonicalSig) -> Handle<Code> {
    // Build a name in the form "c-wasm-entry:<params>:<returns>".
    let kMaxNameLen: usize = 128;
    let kNamePrefixLen: usize = 13;
    let mut name_buffer = unique_ptr_i8_array::new_445(rt::operator_new(size_of::<[i8; 128]>()) as *mut i8);
    let _name_buffer = rt::guard(&raw mut name_buffer);
    rt::memcpy_inline(
        name_buffer.get() as *mut rt::c_void,
        c"c-wasm-entry:".as_ptr() as *const rt::c_void,
        kNamePrefixLen,
    );
    PrintSignature(
        base_VectorOf_T_usize_249_a1b3f::<i8>(name_buffer.get(), kMaxNameLen).op_add(kNamePrefixLen),
        sig,
        b':' as i8,
    );
    // Run the compilation job synchronously.
    let mut job = Pipeline::NewWasmTurboshaftWrapperCompilationJob(
        isolate,
        sig,
        WrapperCompilationInfo {
            code_kind: code_kind::C_WASM_ENTRY,
            import_kind: kDefaultImportCallKind,
            expected_arity: 0,
            suspend: kNoSuspend,
        },
        unique_ptr_i8_array::__Cr_new_T_79e49(&raw mut name_buffer),
        &AssemblerOptions::Default_(isolate),
    );
    let _job = rt::guard(&raw mut job);
    let _cmp = base_CmpNEImpl_T_T_425_6be21(
        OptimizedCompilationJob::ExecuteJob(
            job.op_arrow() as *mut OptimizedCompilationJob,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
            std::ptr::null_mut::<LocalIsolate>(),
        ),
        CompilationJob::FAILED,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"job->ExecuteJob(isolate->counters()->runtime_call_stats(), nullptr) != CompilationJob::FAILED"
    );
    let _cmp = base_CmpNEImpl_T_T_425_6be21(
        OptimizedCompilationJob::FinalizeJob(job.op_arrow() as *mut OptimizedCompilationJob, isolate),
        CompilationJob::FAILED,
    );
    rt::check!(_cmp, V8_Fatal, c"job->FinalizeJob(isolate) != CompilationJob::FAILED");
    OptimizedCompilationInfo::code(TurboshaftCompilationJob::compilation_info(job.op_arrow()))
}

pub unsafe fn WasmAssemblerOptions() -> AssemblerOptions {
    // Relocation info required to serialize {WasmCode} for proper functions.
    AssemblerOptions {
        record_reloc_info_for_serialization: true,
        enable_root_relative_access: false,
        enable_simulator_code: false,
        isolate_independent_code: false,
        builtin_call_jump_mode: builtin_call_jump_mode::kAbsolute,
        use_pc_relative_calls_and_jumps_for_mksnapshot: false,
        generating_embedded_builtin: false,
        code_range_base: 0,
        collect_win64_unwind_info: false,
        emit_code_comments: FlagValues::code_comments.to_bool(),
        is_wasm: true,
    }
}

pub unsafe fn WasmStubAssemblerOptions() -> AssemblerOptions {
    // Relocation info not necessary because stubs are not serialized.
    // TODO(jkummerow): Would it be better to have a far jump table in
    // the wrapper cache's code space, and call builtins through that?
    AssemblerOptions {
        record_reloc_info_for_serialization: false,
        enable_root_relative_access: false,
        enable_simulator_code: false,
        isolate_independent_code: false,
        builtin_call_jump_mode: builtin_call_jump_mode::kIndirect,
        use_pc_relative_calls_and_jumps_for_mksnapshot: false,
        generating_embedded_builtin: false,
        code_range_base: 0,
        collect_win64_unwind_info: false,
        emit_code_comments: FlagValues::code_comments.to_bool(),
        is_wasm: true,
    }
}

pub type CallOrigin = u32;
pub const kCalledFromWasm: CallOrigin = 0;
pub const kCalledFromJS: CallOrigin = 1;

/// c_entry_fp
pub static kCWasmEntrySigTypes: rt::Const<[MachineType; 5]> = rt::Const::new([
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kNone },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kUint32 },
    MachineType { representation_: machine_representation::kTagged, semantic_: machine_semantic::kAny },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kNone },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kNone },
]);

pub static kCWasmEntrySig: rt::Const<Signature<MachineType>> = rt::Const::new(Signature::<MachineType> {
    return_count_: 1,
    parameter_count_: 4,
    reps_: kCWasmEntrySigTypes.p() as *const MachineType,
});

#[inline]
pub unsafe fn CWasmEntrySignature() -> *const Signature<MachineType> { kCWasmEntrySig.p() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationData {
    pub func_body: *const FunctionBody,
    pub wire_bytes_storage: *const WireBytesStorage,
    pub node_origins: *mut NodeOriginTable,
    pub assumptions: unique_ptr_AssumptionsJournal,
    pub source_positions: *mut SourcePositionTable,
    pub func_index: i32,
    pub validate_callees: StrongAlias<ValidationFlagTag, bool>,
}

impl rt::Destroy for WasmCompilationData {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCompilationData) { WasmCompilationData::dtor(this) }
}

impl WasmCompilationData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_AssumptionsJournal::__Cr_dtor_ca6b9(&raw mut (*this).assumptions);
    }

    #[inline]
    pub unsafe fn new(func_body: *const FunctionBody) -> Self {
        Self {
            func_body,
            wire_bytes_storage: std::ptr::null::<WireBytesStorage>(),
            node_origins: std::ptr::null_mut::<NodeOriginTable>(),
            assumptions: unique_ptr_AssumptionsJournal::new_157(),
            source_positions: std::ptr::null_mut::<SourcePositionTable>(),
            func_index: 0,
            validate_callees: kAlreadyValidated,
        }
    }

    #[inline]
    pub unsafe fn body_size(this: *mut Self) -> usize {
        rt::ptr_diff((*(*this).func_body).end, (*(*this).func_body).start) as usize
    }
}
