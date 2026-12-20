// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-in-js-inlining-reducer-inl.h
// What libv8.so has in another form than src/compiler/turboshaft/wasm_in_js_inlining_reducer.rs, or alone.

use super::*;
use crate::src::base::logging::unreachable;

impl WasmInJSInliningReducer {
    pub unsafe fn try_inline_wasm_body(
        this: *mut Self,
        inlined_data: *const WasmInlinedFunctionData,
        arguments: ConstVector<OpIndex>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> WasmBodyInliningResult {
        let native_module = (*inlined_data).native_module;
        let func_idx = (*inlined_data).function_index;
        let mut frame_state = (*inlined_data).js_caller_frame_state;
        let module = NativeModule::module(native_module);
        let func =
            vector::<WasmFunction, allocator<WasmFunction>>::index(&raw const (*module).functions, func_idx as usize);
        if V8_FLAGS.trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                rt::temp!(t_2, string);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl::<StdoutStream, 14>(
                        shl_wasm_module(
                            shl::<StdoutStream, 12>(
                                shl_string_2(
                                    shl::<StdoutStream, 3>(
                                        shl_2::<StdoutStream, u32>(
                                            shl::<StdoutStream, 28>(
                                                t.live(),
                                                rt::literal(b"Considering Wasm function [\0"),
                                            ),
                                            func_idx,
                                        ),
                                        rt::literal(b"] \0"),
                                    ),
                                    {
                                        JSInliner::wasm_function_name_for_trace(
                                            t_2.p(),
                                            native_module,
                                            func_idx as i32,
                                        );
                                        t_2.live()
                                    },
                                ),
                                rt::literal(b" of module \0"),
                            ),
                            module,
                        ),
                        rt::literal(b" for inlining\0"),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
        // TODO(353475584): Support 32-bit platforms by using `Int64LoweringReducer`
        // in the JS pipeline.
        if !is64() {
            if V8_FLAGS.trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl::<StdoutStream, 51>(
                            t.live(),
                            rt::literal(b"- not inlining: 32-bit platforms are not supported\0"),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
            return WasmBodyInliningResult::failed();
        }
        if func_idx < (*module).num_imported_functions {
            if V8_FLAGS.trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl::<StdoutStream, 45>(
                            t.live(),
                            rt::literal(b"- not inlining: call to an imported function\0"),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
            return WasmBodyInliningResult::failed();
        }
        let has_current_catch_block = !AssemblerWasmInJSInliningReducer::current_catch_block(Self::asm(this)).is_null();
        if *LazyDeoptOnThrow::to_bool(&raw const lazy_deopt_on_throw) {
            // Maglev either emits a catch block or uses lazy deopt on throw, but never
            // both.
            // TODO(mliedtke,dlehmann): Support lazy deopts in Wasm in order to allow
            // inlining calls that have LazyDeoptOnThrow{true}.
            if V8_FLAGS.trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl::<StdoutStream, 56>(
                            t.live(),
                            rt::literal(b"- not inlining: call marked with LazyDeoptOnThrow{true}\0"),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
            return WasmBodyInliningResult::failed();
        }
        if has_current_catch_block {
            // TODO(dlehmann): Currently, we never inline into try-blocks due to Wasm
            // traps ignoring catch handlers in the inlined JS frame.
            // Relax this in the future (but this would be an extension over the old
            // Turbofan inlining, so it's not in the MVP.)
            if V8_FLAGS.trace_turbo_inlining.to_bool() {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    ostream::shl(
                        shl::<StdoutStream, 45>(
                            t.live(),
                            rt::literal(b"- not inlining: a current catch block is set\0"),
                        ) as *mut ostream,
                        Some(endl),
                    );
                }
            }
            return WasmBodyInliningResult::failed();
        }
        let module_bytes = NativeModule::wire_bytes(native_module);
        let start = module_bytes.begin().offset((*func).code.offset() as isize);
        let end = module_bytes.begin().offset((*func).code.end_offset() as isize);
        let func_body = FunctionBody::new((*func).sig, (*func).code.offset(), start, end);
        rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
        let mut detected = WasmDetectedFeatures::new();
        // JS-to-Wasm wrapper inlining doesn't support multi-value at the moment,
        // so we should never reach here with more than 1 return value.
        let mut arguments_without_instance = arguments.sub_vector_from(1);
        let mut trusted_instance_data =
            V::<WasmTrustedInstanceData>::from_op_index(*arguments.index(WASM_INSTANCE_DATA_PARAMETER_INDEX as usize));
        let inlinee_body_and_rest = AssemblerWasmInJSInliningReducer::new_block(Self::asm(this));
        AssemblerOpInterfaceWasmInJSInliningReducer::goto::<
            Self,
            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
            Self,
            AssemblerWasmInJSInliningReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), inlinee_body_and_rest);
        // First pass: Decode Wasm body to see if we could inline or would bail out.
        // Emit into an unreachable block. We are not interested in the operations at
        // this point, only in the decoder status afterwards.
        let unreachable = AssemblerWasmInJSInliningReducer::new_block(Self::asm(this));
        AssemblerWasmInJSInliningReducer::bind(Self::asm(this), unreachable);
        {
            rt::object!(
                can_inline_decoder = WasmFullDecoderAssembler::construct(
                    AssemblerWasmInJSInliningReducer::phase_zone(Self::asm(this)),
                    env.module,
                    env.enabled_features,
                    &raw mut detected,
                    &raw const func_body,
                    Self::asm(this),
                    &raw mut arguments_without_instance,
                    &raw mut trusted_instance_data,
                    &raw mut frame_state,
                    NOT_INLINED_STATIC.p()
                )
            );
            WasmFullDecoderAssembler::decode_no_validation_tag(can_inline_decoder);
            // The function was already validated, so decoding can only fail if we
            // bailed out due to an unsupported instruction.
            if !Decoder::ok(can_inline_decoder as *const Decoder) {
                if V8_FLAGS.trace_turbo_inlining.to_bool() {
                    {
                        rt::temp!(t, StdoutStream);
                        StdoutStream::construct(t.p());
                        ostream::shl(
                            shl_string_2(
                                shl::<StdoutStream, 17>(t.live(), rt::literal(b"- not inlining: \0")),
                                WasmError::message(Decoder::error(can_inline_decoder as *const Decoder)),
                            ) as *mut ostream,
                            Some(endl),
                        );
                    }
                }
                AssemblerWasmInJSInliningReducer::bind(Self::asm(this), inlinee_body_and_rest);
                return WasmBodyInliningResult::failed();
            }
        }
        // The inlining succeeded, register the inlined Wasm function in the
        // compilation info.
        let mut inlining_id = OptimizedCompilationInfo::add_inlined_function(
            PipelineData::info(AssemblerWasmInJSInliningReducer::data(Self::asm(this))),
            (*inlined_data).shared_fct_info,
            Handle::<BytecodeArray>::new(),
            (*inlined_data).call_pos,
        );
        // Second pass: Actually emit the inlinee instructions now.
        AssemblerWasmInJSInliningReducer::bind(Self::asm(this), inlinee_body_and_rest);
        rt::object!(
            emitting_decoder = WasmFullDecoderAssembler::construct_assembler(
                AssemblerWasmInJSInliningReducer::phase_zone(Self::asm(this)),
                env.module,
                env.enabled_features,
                &raw mut detected,
                &raw const func_body,
                Self::asm(this),
                &raw mut arguments_without_instance,
                &raw mut trusted_instance_data,
                &raw mut frame_state,
                &raw mut inlining_id
            )
        );
        WasmFullDecoderAssembler::decode_no_validation_tag(emitting_decoder);
        PipelineData::set_wasm_in_js_inlined_any_body(AssemblerWasmInJSInliningReducer::data(Self::asm(this)));
        if V8_FLAGS.trace_turbo_inlining.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl::<StdoutStream, 25>(t.live(), rt::literal(b"- inlining Wasm function\0")) as *mut ostream,
                    Some(endl),
                );
            }
        }
        WasmInJsInliningInterface::result(WasmFullDecoderAssembler::interface(emitting_decoder))
    }
}

impl WasmInJsInliningInterface {
    #[inline]
    pub unsafe fn un_op_impl(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        opcode: WasmOpcode,
        arg: OpIndex,
        input_type: ValueType,
    ) -> OpIndex {
        match opcode {
            EXPR_I32_EQZ => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                    ConstOrV::<Word32, u32>::new(0),
                )
                .base;
            }
            EXPR_F32_ABS => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::float32_abs::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F32_NEG => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::float32_negate::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F32_SQRT => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::float32_sqrt::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F64_ABS => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::float64_abs::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F64_NEG => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::float64_negate::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F64_SQRT => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::float64_sqrt::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F64_S_CONVERT_I32 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::change_int32_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F64_U_CONVERT_I32 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::change_uint32_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F32_S_CONVERT_I32 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::change_int32_to_float32::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F32_U_CONVERT_I32 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::change_uint32_to_float32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F32_CONVERT_F64 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::truncate_float64_to_float32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F64_CONVERT_F32 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::change_float32_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_F32_REINTERPRET_I32 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::bitcast_word32_to_float32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_I32_REINTERPRET_F32 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::bitcast_float32_to_word32::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_I32_CLZ => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::word32_count_leading_zeros::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_I32_S_EXTEND_I8 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::word32_sign_extend8::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_I32_S_EXTEND_I16 => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::word32_sign_extend16::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(arg),
                )
                .base;
            }
            EXPR_REF_IS_NULL => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::is_null(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(arg),
                    input_type,
                )
                .base;
            }
            EXPR_REF_AS_NON_NULL => {
                // We abuse ref.as_non_null opcode (which is ordinarily a binary op and
                // not otherwise used in this switch) as a sentinel for the negation of
                // ref.is_null. See `function-body-decoder-impl.h`
                return AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::is_null(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_op_index(arg),
                        input_type,
                    )),
                    ConstOrV::<Word32, u32>::new(0),
                )
                .base;
            }
            EXPR_ANY_CONVERT_EXTERN => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::any_convert_extern::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(arg),
                    input_type.base.is_shared(),
                    input_type.base.is_nullable(),
                )
                .base;
            }
            EXPR_EXTERN_CONVERT_ANY => {
                return AssemblerOpInterfaceWasmInJSInliningReducer::extern_convert_any::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(arg),
                    input_type.base.is_nullable(),
                )
                .base;
            }
            // We currently don't support operations that:
            // - could trap,
            // - call a builtin,
            // - need the instance,
            // - require later Int64Lowering (which is currently only compatible with
            //   the Wasm pipeline).
            EXPR_I32_CONVERT_I64
            | EXPR_I64_S_CONVERT_I32
            | EXPR_I64_U_CONVERT_I32
            | EXPR_F64_REINTERPRET_I64
            | EXPR_I64_REINTERPRET_F64
            | EXPR_I64_CLZ
            | EXPR_I64_EQZ
            | EXPR_I64_S_EXTEND_I8
            | EXPR_I64_S_EXTEND_I16
            | EXPR_I64_S_EXTEND_I32
            | EXPR_I32_S_CONVERT_F32
            | EXPR_I32_U_CONVERT_F32
            | EXPR_I32_S_CONVERT_F64
            | EXPR_I32_U_CONVERT_F64
            | EXPR_I64_S_CONVERT_F32
            | EXPR_I64_U_CONVERT_F32
            | EXPR_I64_S_CONVERT_F64
            | EXPR_I64_U_CONVERT_F64
            | EXPR_I32_S_CONVERT_SAT_F32
            | EXPR_I32_U_CONVERT_SAT_F32
            | EXPR_I32_S_CONVERT_SAT_F64
            | EXPR_I32_U_CONVERT_SAT_F64
            | EXPR_I64_S_CONVERT_SAT_F32
            | EXPR_I64_U_CONVERT_SAT_F32
            | EXPR_I64_S_CONVERT_SAT_F64
            | EXPR_I64_U_CONVERT_SAT_F64
            | EXPR_I32_CTZ
            | EXPR_I32_POPCNT
            | EXPR_F32_FLOOR
            | EXPR_F32_CEIL
            | EXPR_F32_TRUNC
            | EXPR_F32_NEAREST_INT
            | EXPR_F64_FLOOR
            | EXPR_F64_CEIL
            | EXPR_F64_TRUNC
            | EXPR_F64_NEAREST_INT
            | EXPR_I64_CTZ
            | EXPR_I64_POPCNT
            | EXPR_F32_S_CONVERT_I64
            | EXPR_F32_U_CONVERT_I64
            | EXPR_F64_S_CONVERT_I64
            | EXPR_F64_U_CONVERT_I64 => {
                // Not supported, but we are aware of it. Bailout below.
            }
            _ => {
                // Fuzzers should alert us when we forget ops, but it's not security
                // critical, so we just bailout below as well.
            }
        }
        Self::bailout(this, decoder);
        V::<Any>::invalid().base
    }

    #[inline]
    pub unsafe fn bin_op_impl(
        this: *mut Self,
        decoder: *mut WasmFullDecoderAssembler,
        opcode: WasmOpcode,
        lhs: OpIndex,
        rhs: OpIndex,
    ) -> V<Any> {
        match opcode {
            EXPR_I32_ADD => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_SUB => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_sub(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_MUL => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_mul(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_AND => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_IOR => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_or(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_XOR => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_xor(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_SHL => {
                // If possible, the bitwise-and gets optimized away later.
                return V::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_shift_left(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(rhs),
                        ConstOrV::<Word32, u32>::new(0x1f),
                    )),
                ));
            }
            EXPR_I32_SHR_S => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::word32_shift_right_arithmetic_2::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        AssemblerWasmInJSInliningReducer,
                        GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                        WasmInJSInliningReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_op_index(rhs),
                                ConstOrV::<Word32, u32>::new(0x1f),
                            ),
                        ),
                    ),
                );
            }
            EXPR_I32_SHR_U => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::word32_shift_right_logical_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_op_index(rhs),
                                ConstOrV::<Word32, u32>::new(0x1f),
                            ),
                        ),
                    ),
                );
            }
            EXPR_I32_ROR => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_rotate_right::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer,
                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                    WasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(rhs),
                        ConstOrV::<Word32, u32>::new(0x1f),
                    )),
                ));
            }
            EXPR_I32_ROL => {
                if SupportedOperations::word32_rol() {
                    return V::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_rotate_left::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                        AssemblerWasmInJSInliningReducer,
                        GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                        WasmInJSInliningReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_op_index(rhs),
                                ConstOrV::<Word32, u32>::new(0x1f),
                            ),
                        ),
                    ));
                } else {
                    return V::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_rotate_right::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                        AssemblerWasmInJSInliningReducer,
                        GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                        WasmInJSInliningReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::word32_sub(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::new(32),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                                    ConstOrV::<Word32, u32>::new(0x1f),
                                ),
                            ),
                        )),
                    ));
                }
            }
            EXPR_I32_EQ => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_NE => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                        ConstOrV::<Word32, u32>::from_op_index(rhs),
                    )),
                    ConstOrV::<Word32, u32>::new(0),
                ));
            }
            EXPR_I32_LT_S => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::int32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_LE_S => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::int32_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                        ConstOrV::<Word32, u32>::from_op_index(rhs),
                    ),
                );
            }
            EXPR_I32_LT_U => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                ));
            }
            EXPR_I32_LE_U => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::uint32_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                        ConstOrV::<Word32, u32>::from_op_index(rhs),
                    ),
                );
            }
            EXPR_I32_GT_S => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::int32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                ));
            }
            EXPR_I32_GE_S => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::int32_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(rhs),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ),
                );
            }
            EXPR_I32_GT_U => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(rhs),
                    ConstOrV::<Word32, u32>::from_op_index(lhs),
                ));
            }
            EXPR_I32_GE_U => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::uint32_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_op_index(rhs),
                        ConstOrV::<Word32, u32>::from_op_index(lhs),
                    ),
                );
            }
            EXPR_F32_COPY_SIGN => {
                let lhs_without_sign = AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmInJSInliningReducer::bitcast_float32_to_word32::<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                            WasmInJSInliningReducer,
                            AssemblerWasmInJSInliningReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float32, f32>::from_op_index(lhs),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(0x7fffffff),
                );
                let rhs_sign = AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmInJSInliningReducer::bitcast_float32_to_word32::<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                            WasmInJSInliningReducer,
                            AssemblerWasmInJSInliningReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float32, f32>::from_op_index(rhs),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(0x80000000),
                );
                return V::from_v::<Float32>(AssemblerOpInterfaceWasmInJSInliningReducer::bitcast_word32_to_float32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::word32_bitwise_or(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(lhs_without_sign),
                        ConstOrV::<Word32, u32>::from_v(rhs_sign),
                    )),
                ));
            }
            EXPR_F32_ADD => {
                return V::<Any>::from_v::<Float32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_add::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                ));
            }
            EXPR_F32_SUB => {
                return V::<Any>::from_v::<Float32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_sub::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                ));
            }
            EXPR_F32_MUL => {
                return V::<Any>::from_v::<Float32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_mul::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                ));
            }
            EXPR_F32_DIV => {
                return V::<Any>::from_v::<Float32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_div::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                ));
            }
            EXPR_F32_EQ => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                ));
            }
            EXPR_F32_NE => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::float32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_op_index(lhs),
                        ConstOrV::<Float32, f32>::from_op_index(rhs),
                    )),
                    ConstOrV::<Word32, u32>::new(0),
                ));
            }
            EXPR_F32_LT => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                ));
            }
            EXPR_F32_LE => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::float32_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_op_index(lhs),
                        ConstOrV::<Float32, f32>::from_op_index(rhs),
                    ),
                );
            }
            EXPR_F32_GT => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                ));
            }
            EXPR_F32_GE => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::float32_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_op_index(rhs),
                        ConstOrV::<Float32, f32>::from_op_index(lhs),
                    ),
                );
            }
            EXPR_F32_MIN => {
                return V::<Any>::from_v::<Float32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_min::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                ));
            }
            EXPR_F32_MAX => {
                return V::<Any>::from_v::<Float32>(AssemblerOpInterfaceWasmInJSInliningReducer::float32_max::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(rhs),
                    ConstOrV::<Float32, f32>::from_op_index(lhs),
                ));
            }
            EXPR_F64_ADD => {
                return V::<Any>::from_v::<Float64>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_add::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                ));
            }
            EXPR_F64_SUB => {
                return V::<Any>::from_v::<Float64>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_sub::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                ));
            }
            EXPR_F64_MUL => {
                return V::<Any>::from_v::<Float64>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_mul::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                ));
            }
            EXPR_F64_DIV => {
                return V::<Any>::from_v::<Float64>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_div::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                ));
            }
            EXPR_F64_EQ => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                ));
            }
            EXPR_F64_NE => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmInJSInliningReducer::float64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_op_index(lhs),
                        ConstOrV::<Float64, f64>::from_op_index(rhs),
                    )),
                    ConstOrV::<Word32, u32>::new(0),
                ));
            }
            EXPR_F64_LT => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                ));
            }
            EXPR_F64_LE => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::float64_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_op_index(lhs),
                        ConstOrV::<Float64, f64>::from_op_index(rhs),
                    ),
                );
            }
            EXPR_F64_GT => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                ));
            }
            EXPR_F64_GE => {
                return V::<Any>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmInJSInliningReducer::float64_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_op_index(rhs),
                        ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ),
                );
            }
            EXPR_F64_MIN => {
                return V::<Any>::from_v::<Float64>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_min::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                ));
            }
            EXPR_F64_MAX => {
                return V::<Any>::from_v::<Float64>(AssemblerOpInterfaceWasmInJSInliningReducer::float64_max::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    WasmInJSInliningReducer,
                    AssemblerWasmInJSInliningReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_op_index(lhs),
                    ConstOrV::<Float64, f64>::from_op_index(rhs),
                ));
            }
            EXPR_REF_EQ => {
                return V::<Any>::from_v::<Word32>(AssemblerOpInterfaceWasmInJSInliningReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<MaybeObject>::from_op_index(lhs),
                    V::<MaybeObject>::from_op_index(rhs),
                ));
            }
            // We currently don't support operations that:
            // - could trap,
            // - call a builtin,
            // - need the instance,
            // - require later Int64Lowering (which is currently only compatible with
            //   the Wasm pipeline).
            EXPR_I64_ADD | EXPR_I64_SUB | EXPR_I64_MUL | EXPR_I64_AND | EXPR_I64_IOR | EXPR_I64_XOR | EXPR_I64_SHL
            | EXPR_I64_SHR_S | EXPR_I64_SHR_U | EXPR_I64_ROR | EXPR_I64_ROL | EXPR_I64_EQ | EXPR_I64_NE
            | EXPR_I64_LT_S | EXPR_I64_LE_S | EXPR_I64_LT_U | EXPR_I64_LE_U | EXPR_I64_GT_S | EXPR_I64_GE_S
            | EXPR_I64_GT_U | EXPR_I64_GE_U | EXPR_F64_COPY_SIGN | EXPR_I32_DIV_S | EXPR_I32_DIV_U | EXPR_I32_REM_S
            | EXPR_I32_REM_U | EXPR_I64_DIV_S | EXPR_I64_DIV_U | EXPR_I64_REM_S | EXPR_I64_REM_U => {
                // Not supported, but we are aware of it. Bailout below.
            }
            _ => {
                // Fuzzers should alert us when we forget ops, but it's not security
                // critical, so we just bailout below as well.
            }
        }
        Self::bailout(this, decoder);
        V::invalid()
    }
}
