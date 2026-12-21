// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/setup-builtins-internal.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{KB, MB};
use crate::lib::fstream::ofstream;
use crate::lib::functional::{__policy_storage, function, function_5};
use crate::lib::ios::ios_base;
use crate::lib::math::ceil_2;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::builtins::builtins::{Builtin, Builtins, Generate, inc};
use crate::src::builtins::builtins_effects_analyzer::BuiltinsEffectsAnalyzer;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode, external_assembler_buffer};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::interface_descriptors::CallDescriptors_Key;
use crate::src::codegen::macro_assembler::FrameScope;
use crate::src::codegen::reloc_info::{ICacheFlushMode, RelocInfo, RelocInfoMode, WritableRelocIterator};
use crate::src::codegen::x64::assembler_x64::NO_SAFEPOINT_TABLE;
use crate::src::codegen::x64::constants_x64::MAX_PC_RELATIVE_CODE_RANGE_IN_MB;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::JAVA_SCRIPT_CALL_CODE_START_REGISTER;
use crate::src::common::code_memory_access::{JitAllocationType, ThreadIsolation, WritableJitAllocation};
use crate::src::compiler::code_assembler::{BuiltinCompilationScheduler, CodeAssemblerState};
use crate::src::compiler::pipeline::Pipeline;
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, handle};
use crate::src::heap::factory::CodeBuilder;
use crate::src::init::setup_isolate::SetupIsolateDelegate;
use crate::src::interpreter::bytecode_operands::OperandScale;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::interpreter::interpreter_generator::generate_bytecode_handler;
use crate::src::objects::casting::{CastTraitsImpl, is, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::objects::{CastTraitsCode, Object, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::base::thread_id::ThreadId, src::codegen::macro_assembler_base::MacroAssemblerBase,
    src::interpreter::bytecodes::Bytecodes,
};

pub unsafe fn get_profile_for_builtin(id: Builtin, name: Ptr<i8>) -> Ptr<ProfileDataFromFile> {
    ProfileDataFromFile::try_read(name)
}

pub const BUFFER_SIZE: i32 = 128 * KB;

pub unsafe fn builtin_assembler_options(isolate: Ptr<Isolate>, builtin: Builtin) -> AssemblerOptions {
    let mut options = AssemblerOptions::default(isolate);
    check!(!options.isolate_independent_code, c"!options.isolate_independent_code");
    check!(!options.collect_win64_unwind_info, c"!options.collect_win64_unwind_info");
    // V8_ENABLE_DRUMBRAKE
    if BuiltinLookup::is_wasm_builtin_id(builtin)
        || builtin == builtin::JSToWasmWrapper
        || builtin == builtin::JSToWasmHandleReturns
        || builtin == builtin::WasmReturnPromiseOnSuspendAsm
        || builtin == builtin::JSToWasmStressSwitchStacksAsm
        || builtin == builtin::WasmToJsWrapperCSA
    {
        options.is_wasm = true;
    }
    if !isolate.is_generating_embedded_builtins() {
        return options;
    }
    let code_region = isolate.heap_mut().code_region();
    let pc_relative_calls_fit_in_code_range = !code_region.is_empty()
        && ceil_2((code_region.size() / MB as usize) as f32) <= MAX_PC_RELATIVE_CODE_RANGE_IN_MB as f32;
    // Mksnapshot ensures that the code range is small enough to guarantee that
    // PC-relative call/jump instructions can be used for builtin to builtin
    // calls/tail calls. The embedded builtins blob generator also ensures that.
    // However, there are serializer tests, where we force isolate creation at
    // runtime and at this point, Code space isn't restricted to a
    // size s.t. PC-relative calls may be used. So, we fall back to an indirect
    // mode.
    options.use_pc_relative_calls_and_jumps_for_mksnapshot = pc_relative_calls_fit_in_code_range;
    options.builtin_call_jump_mode = BuiltinCallJumpMode::ForMksnapshot;
    options.isolate_independent_code = true;
    options.collect_win64_unwind_info = true;
    if builtin == builtin::InterpreterEntryTrampolineForProfiling {
        // InterpreterEntryTrampolineForProfiling must be generated in a position
        // independent way because it might be necessary to create a copy of the
        // builtin in the code space if the v8_flags.interpreted_frames_native_stack
        // is enabled.
        options.builtin_call_jump_mode = BuiltinCallJumpMode::Indirect;
    }
    options
}

pub unsafe fn build_placeholder(isolate: Ptr<Isolate>, builtin: Builtin) -> DirectHandle<Code> {
    rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
    rt::local!(buffer, [u8; BUFFER_SIZE as usize]);
    rt::object!(
        masm = MacroAssembler::construct(
            isolate,
            CodeObjectRequired::new(true),
            external_assembler_buffer(buffer.cast(), BUFFER_SIZE)
        )
    );
    rt::dcheck!(!MacroAssemblerBase::has_frame(&*masm));
    {
        let _frame_scope = rt::scoped(FrameScope::new(masm, StackFrame::NO_FRAME_TYPE));
        // The contents of placeholder don't matter, as long as they don't create
        // embedded constants or external references.
        masm.move_smi(JAVA_SCRIPT_CALL_CODE_START_REGISTER, Smi::zero());
        masm.call(JAVA_SCRIPT_CALL_CODE_START_REGISTER);
    }
    let mut desc = CodeDesc::new();
    masm.get_code_isolate(isolate, desc.p());
    let code: Handle_2<Code> = {
        rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::BUILTIN));
        t.set_self_reference(Handle::from_handle(masm.code_object())).set_builtin(builtin).build()
    };
    DirectHandle::from_handle(scope.close_and_escape(code))
}

#[inline(never)]
pub unsafe fn build_with_macro_assembler(
    isolate: Ptr<Isolate>,
    builtin: Builtin,
    generator: Option<unsafe fn(*mut MacroAssembler)>,
    s_name: Ptr<i8>,
) -> Tagged<Code> {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(buffer, [u8; BUFFER_SIZE as usize]);
    rt::object!(
        masm = MacroAssembler::construct_assembler_options(
            isolate,
            Ptr::to(&mut builtin_assembler_options(isolate, builtin)),
            CodeObjectRequired::new(true),
            external_assembler_buffer(buffer.cast(), BUFFER_SIZE)
        )
    );
    masm.set_builtin(builtin);
    rt::dcheck!(!MacroAssemblerBase::has_frame(&*masm));
    masm.code_entry();
    rt::known(generator)(masm.raw());
    let mut handler_table_offset: i32 = 0;
    // js_entry builtins are a special case and need to generate a handler table.
    rt::dcheck!(Builtins::KindOf(builtin::JSEntry) == Builtins::ASM);
    rt::dcheck!(Builtins::KindOf(builtin::JSConstructEntry) == Builtins::ASM);
    rt::dcheck!(Builtins::KindOf(builtin::JSRunMicrotasksEntry) == Builtins::ASM);
    if Builtins::IsJSEntryVariant(builtin) {
        handler_table_offset = HandlerTable::emit_return_table_start(masm.cast());
        HandlerTable::emit_return_entry(masm.cast(), 0, isolate.builtins().js_entry_handler_offset());
    }
    if builtin == builtin::WasmReturnPromiseOnSuspendAsm {
        handler_table_offset = HandlerTable::emit_return_table_start(masm.cast());
        HandlerTable::emit_return_entry(masm.cast(), 0, isolate.builtins().jspi_prompt_handler_offset());
    }
    let mut desc = CodeDesc::new();
    masm.get_code_with_safepoint_table_builder(
        isolate.main_thread_local_isolate(),
        desc.p(),
        *NO_SAFEPOINT_TABLE.p(),
        handler_table_offset,
    );
    let mut parameter_count: i32 = 0;
    if builtin == builtin::WasmResume || builtin == builtin::WasmReject {
        parameter_count = Builtins::GetFormalParameterCount(builtin);
    }
    let code: DirectHandle<Code> = {
        rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::BUILTIN));
        <DirectHandle<Code>>::from_handle(
            t.set_self_reference(Handle::from_handle(masm.code_object()))
                .set_builtin(builtin)
                .set_parameter_count(parameter_count as u16)
                .build(),
        )
    };
    code.deref()
}

pub unsafe fn build_adaptor(
    isolate: Ptr<Isolate>,
    builtin: Builtin,
    builtin_address: usize,
    name: Ptr<i8>,
) -> Tagged<Code> {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(buffer, [u8; BUFFER_SIZE as usize]);
    rt::object!(
        masm = MacroAssembler::construct_assembler_options(
            isolate,
            Ptr::to(&mut builtin_assembler_options(isolate, builtin)),
            CodeObjectRequired::new(true),
            external_assembler_buffer(buffer.cast(), BUFFER_SIZE)
        )
    );
    masm.set_builtin(builtin);
    rt::dcheck!(!MacroAssemblerBase::has_frame(&*masm));
    let formal_parameter_count = Builtins::GetFormalParameterCount(builtin);
    Generate::Adaptor(masm.raw(), formal_parameter_count, builtin_address);
    let mut desc = CodeDesc::new();
    masm.get_code_isolate(isolate, desc.p());
    let code: DirectHandle<Code> = {
        rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::BUILTIN));
        <DirectHandle<Code>>::from_handle(
            t.set_self_reference(Handle::from_handle(masm.code_object()))
                .set_builtin(builtin)
                .set_parameter_count(formal_parameter_count as u16)
                .build(),
        )
    };
    code.deref()
}

pub unsafe fn compile_js_linkage_code_stub_builtin(
    isolate: Ptr<Isolate>,
    builtin: Builtin,
    generator: Ptr<function<*const __policy_storage, *mut CodeAssemblerState>>,
    installer: Ptr<function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>>,
    argc: i32,
    name: Ptr<i8>,
    finalize_order: i32,
    scheduler: Ptr<BuiltinCompilationScheduler>,
) {
    // TODO(nicohartmann): Remove this once `BuildWithTurboshaftAssemblerJS` has
    // an actual use.
    rt::scoped!(unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>, job = Pipeline::new_js_linkage_code_stub_builtin_compilation_job(isolate, builtin, Ptr::to(&mut rt::scoped(function::new_copy(generator)).0), Ptr::to(&mut rt::scoped(function_5::new_copy(installer)).0), Ptr::to(&mut builtin_assembler_options(isolate, builtin)), argc, name, get_profile_for_builtin(builtin, name), finalize_order));
    scheduler.compile_code(isolate, unique_ptr::new_move(job.p()));
}

/// Builder for builtins implemented in TurboFan with call_stub linkage.
pub unsafe fn compile_cs_linkage_code_stub_builtin(
    isolate: Ptr<Isolate>,
    builtin: Builtin,
    generator: Ptr<function<*const __policy_storage, *mut CodeAssemblerState>>,
    installer: Ptr<function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>>,
    interface_descriptor: CallDescriptors_Key,
    name: Ptr<i8>,
    finalize_order: i32,
    scheduler: Ptr<BuiltinCompilationScheduler>,
) {
    // TODO(nicohartmann): Remove this once `BuildWithTurboshaftAssemblerCS` has
    // an actual use.
    rt::scoped!(unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>, job = Pipeline::new_cs_linkage_code_stub_builtin_compilation_job(isolate, builtin, Ptr::to(&mut rt::scoped(function::new_copy(generator)).0), Ptr::to(&mut rt::scoped(function_5::new_copy(installer)).0), Ptr::to(&mut builtin_assembler_options(isolate, builtin)), interface_descriptor, name, get_profile_for_builtin(builtin, name), finalize_order));
    scheduler.compile_code(isolate, unique_ptr::new_move(job.p()));
}

pub unsafe fn compile_bytecode_handler(
    isolate: Ptr<Isolate>,
    builtin: Builtin,
    operand_scale: OperandScale,
    bytecode: Bytecode,
    installer: Ptr<function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>>,
    finalize_order: i32,
    scheduler: Ptr<BuiltinCompilationScheduler>,
) {
    rt::dcheck!(Bytecodes::bytecode_has_handler(bytecode, operand_scale));
    let name = Builtins::name(builtin);
    let generator = move |state: Ptr<CodeAssemblerState>| {
        generate_bytecode_handler(state, bytecode, operand_scale);
    };
    rt::scoped!(unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>, job = Pipeline::new_bytecode_handler_compilation_job(isolate, builtin, Ptr::to(&mut rt::scoped::<function<*const __policy_storage, *mut CodeAssemblerState>>(rt::function!(generator(_))).0), Ptr::to(&mut rt::scoped(function_5::new_copy(installer)).0), Ptr::to(&mut builtin_assembler_options(isolate, builtin)), name, get_profile_for_builtin(builtin, name), finalize_order));
    scheduler.compile_code(isolate, unique_ptr::new_move(job.p()));
    // TODO(nicohartmann): Remove once it has an unconditional use.
}

impl SetupIsolateDelegate {
    pub unsafe fn add_builtin(builtins: Ptr<Builtins>, builtin: Builtin, code: Tagged<Code>) {
        // DCHECK_EQ(builtin, code->builtin_id());
        builtins.set_code(builtin, code);
    }

    pub unsafe fn populate_with_placeholders(isolate: Ptr<Isolate>) {
        // Fill the builtins list with placeholders. References to these placeholder
        // builtins are eventually replaced by the actual builtins. This is to
        // support circular references between builtins.
        let builtins = isolate.builtins();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let placeholder = build_placeholder(isolate, builtin);
            Self::add_builtin(builtins, builtin, placeholder.deref());
            inc(builtin.p());
        }
    }

    pub unsafe fn replace_placeholders(isolate: Ptr<Isolate>) {
        // Replace references from all builtin code objects to placeholders.
        let builtins = isolate.builtins();
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            {
                let code = builtins.code(builtin);
                let istream = code.instruction_stream();
                rt::object!(
                    WritableJitAllocation,
                    jit_allocation = ThreadIsolation::lookup_jit_allocation(
                        istream.base.address(),
                        istream.size() as usize,
                        JitAllocationType::InstructionStream,
                        true
                    )
                );
                let mut flush_icache = false;
                {
                    rt::local!(
                        it =
                            WritableRelocIterator::construct(jit_allocation, istream, code.constant_pool(), RELOC_MASK)
                    );
                    while !it.done() {
                        'next: {
                            let rinfo = it.rinfo();
                            if RelocInfo::is_code_target_mode(rinfo.rmode()) {
                                let target_code = Code::from_target_address(rinfo.target_address());
                                // DCHECK_IMPLIES(RelocInfo::IsRelativeCodeTarget(rinfo->rmode()),
                                //     Builtins::is_isolate_independent(target_code->builtin_id()));
                                if !target_code.is_builtin() {
                                    break 'next;
                                }
                                let new_target = builtins.code(target_code.builtin_id());
                                rinfo.set_target_address_instruction_stream(
                                    istream,
                                    new_target.instruction_start(),
                                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                                    ICacheFlushMode::SKIP_ICACHE_FLUSH,
                                );
                            } else {
                                rt::dcheck!(RelocInfo::is_embedded_object_mode(RelocInfo::rmode(&*rinfo)));
                                let object = TaggedObject::from_tagged_impl(rinfo.target_object().base);
                                if !is::<
                                    Object,
                                    _,
                                    CastTraitsImpl<Code>,
                                    CastTraitsCode,
                                    (),
                                    _,
                                    CastTraitsCode,
                                    (),
                                    _,
                                    _,
                                    _,
                                    _,
                                >(object)
                                {
                                    break 'next;
                                }
                                let target = trusted_cast::<Code, Object, _, Tagged<Code>>(object);
                                if !target.is_builtin() {
                                    break 'next;
                                }
                                let new_target = builtins.code(target.builtin_id());
                                rinfo.set_target_object_instruction_stream(
                                    istream,
                                    new_target.base,
                                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                                    ICacheFlushMode::SKIP_ICACHE_FLUSH,
                                );
                            }
                            flush_icache = true;
                        }
                        it.next();
                    }
                }
                if flush_icache {
                    flush_instruction_cache(code.instruction_start(), code.instruction_size() as usize);
                }
            }
            inc(builtin.p());
        }
    }
}

pub const RELOC_MASK: i32 = (1 << RelocInfoMode::CODE_TARGET as i32)
    | (1 << RelocInfoMode::FULL_EMBEDDED_OBJECT as i32)
    | (1 << RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT as i32)
    | (1 << RelocInfoMode::RELATIVE_CODE_TARGET as i32);

impl SetupIsolateDelegate {
    pub unsafe fn setup_builtins_internal(isolate: Ptr<Isolate>, compute_builtins_effects: bool) {
        let builtins = isolate.builtins();
        rt::dcheck!(!builtins.initialized);
        let mut builtins_effects_analyzer: Ptr<BuiltinsEffectsAnalyzer> = Ptr::null();
        if compute_builtins_effects {
            builtins_effects_analyzer = BuiltinsEffectsAnalyzer::setup(isolate);
        }
        if !V8_FLAGS.dump_builtins_hashes_to_file.to_value().is_null() {
            // Create an empty file.
            rt::object!(
                t = ofstream::construct_with_c_str(V8_FLAGS.dump_builtins_hashes_to_file.to_value(), ios_base::TRUNC)
            );
        }
        Self::populate_with_placeholders(isolate);
        // Create a scope for the handles in the builtins.
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Generated builtins are temporarily stored in this array to avoid data races
        // on the isolate's builtin table.
        rt::local!(generated_builtins, [Handle_2<Code>; crate::builtin_definitions::COUNT as usize]);
        rt::construct_array(generated_builtins.cast::<Handle_2<Code>>(), rt::len(generated_builtins), |e_2| {
            *e_2.m() = Handle_2::<Code>::new()
        });
        let install_generated_builtin = SetupBuiltinsInternalClosure { generated_builtins, isolate };
        let mut builtins_built_without_job_count: i32 = 0;
        let mut job_creation_order: i32 = 0;
        rt::scoped!(BuiltinCompilationScheduler, scheduler = BuiltinCompilationScheduler::new());
        let mut code = <Tagged<Code>>::new();
        // Build all builtins without jobs first. When concurrent builtin generation
        // is enabled, allocations needs to be deterministic. Having main-thread
        // generated builtins in the middle of the list breaks determinism.
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            'next: {
                let name = Builtins::name(builtin);
                match Builtins::KindOf(builtin) {
                    Builtins::CPP => {
                        code = build_adaptor(isolate, builtin, Builtins::CppEntryOf(builtin), name);
                    }
                    Builtins::ASM => {
                        code = build_with_macro_assembler(
                            isolate,
                            builtin,
                            crate::builtin_generators::ForMacroAssembler(builtin),
                            name,
                        );
                    }
                    _ => break 'next,
                }
                *generated_builtins.cast::<Handle_2<Code>>().offset(Builtins::ToInt(builtin) as isize).m() =
                    handle(code, isolate);
                builtins_built_without_job_count = builtins_built_without_job_count.wrapping_add(1);
            }
            inc(builtin.p());
        }
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let name = Builtins::name(builtin);
            match Builtins::KindOf(builtin) {
                Builtins::TFJ => {
                    {
                        let builtin_2 = builtin;
                        rt::object!(
                            function<*const __policy_storage, *mut CodeAssemblerState>,
                            t = function::<*const __policy_storage, *mut CodeAssemblerState>::construct_2::<
                                Option<unsafe fn(*mut CodeAssemblerState)>,
                                Option<unsafe fn(*mut CodeAssemblerState)>,
                            >(crate::builtin_generators::ForCodeAssembler(builtin))
                        );
                        rt::object!(
                            function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>,
                            t_2 = function_5::<*const __policy_storage, Builtin, *mut Handle_2<Code>>::construct::<
                                SetupBuiltinsInternalClosure,
                            >(install_generated_builtin)
                        );
                        compile_js_linkage_code_stub_builtin(
                            isolate,
                            builtin_2,
                            t,
                            t_2,
                            crate::builtin_table::ParameterCount(builtin),
                            name,
                            job_creation_order,
                            scheduler.p(),
                        );
                    }
                    job_creation_order = job_creation_order.wrapping_add(1);
                }
                Builtins::TFC | Builtins::TFS | Builtins::TFH => {
                    // Return size is from the provided CallInterfaceDescriptor. For
                    // generic TF builtins (stub linkage) and IC builtins/handlers, it is
                    // always 1.
                    {
                        let builtin_2 = builtin;
                        rt::object!(
                            function<*const __policy_storage, *mut CodeAssemblerState>,
                            t = function::<*const __policy_storage, *mut CodeAssemblerState>::construct_2::<
                                Option<unsafe fn(*mut CodeAssemblerState)>,
                                Option<unsafe fn(*mut CodeAssemblerState)>,
                            >(crate::builtin_generators::ForCodeAssembler(builtin))
                        );
                        rt::object!(
                            function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>,
                            t_2 = function_5::<*const __policy_storage, Builtin, *mut Handle_2<Code>>::construct::<
                                SetupBuiltinsInternalClosure,
                            >(install_generated_builtin)
                        );
                        compile_cs_linkage_code_stub_builtin(
                            isolate,
                            builtin_2,
                            t,
                            t_2,
                            crate::builtin_table::Descriptor(builtin),
                            name,
                            job_creation_order,
                            scheduler.p(),
                        );
                    }
                    job_creation_order = job_creation_order.wrapping_add(1);
                }
                Builtins::BCH => {
                    {
                        rt::temp!(t, function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>);
                        compile_bytecode_handler(
                            isolate,
                            builtin,
                            crate::builtin_table::OperandScaleOf(builtin),
                            crate::builtin_table::BytecodeOf(builtin),
                            {
                                t.p().construct(install_generated_builtin);
                                t.live()
                            },
                            job_creation_order,
                            scheduler.p(),
                        );
                    }
                    job_creation_order = job_creation_order.wrapping_add(1);
                }
                _ => {}
            }
            inc(builtin.p());
        }
        scheduler.await_and_finalize_current_batch(isolate);
        let _cmp = crate::builtin_definitions::COUNT
            == builtins_built_without_job_count.wrapping_add(scheduler.builtins_installed_count());
        rt::check!(
            _cmp,
            v8_fatal,
            c"Builtins::kBuiltinCount == builtins_built_without_job_count + scheduler.builtins_installed_count()"
        );
        if compute_builtins_effects {
            rt::dcheck!(!builtins_effects_analyzer.is_null());
            builtins_effects_analyzer.finalize();
        }
        // Add the generated builtins to the isolate.
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            Self::add_builtin(
                builtins,
                builtin,
                (*generated_builtins.cast::<Handle_2<Code>>().offset(Builtins::ToInt(builtin) as isize)).deref(),
            );
            inc(builtin.p());
        }
        Self::replace_placeholders(isolate);
        builtins.MarkInitialized();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetupBuiltinsInternalClosure {
    pub generated_builtins: Ptr<[Handle_2<Code>; crate::builtin_definitions::COUNT as usize]>,
    pub isolate: Ptr<Isolate>,
}

impl SetupBuiltinsInternalClosure {
    #[inline]
    pub unsafe fn call(&self, builtin: Builtin, code: Handle_2<Code>) {
        rt::dcheck!(ThreadId::current().eq(self.isolate.thread_id()));
        *self.generated_builtins.cast::<Handle_2<Code>>().offset(Builtins::ToInt(builtin) as isize).m() = code;
    }
}
