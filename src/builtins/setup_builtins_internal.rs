// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/setup-builtins-internal.cc

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{KB, MB};
use crate::lib::fstream::ofstream;
use crate::lib::functional::{__policy_storage, function, function_5};
use crate::lib::ios::ios_base;
use crate::lib::math::ceil_2;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::type_traits::CallWithArgs;
use crate::src::base::logging::{check, cmp_eq_impl_i32, v8_fatal};
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::baseline::baseline_compiler::Call;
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
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::reloc_info::{
    ICacheFlushMode, RelocInfo, RelocInfoMode, RelocIteratorBase, WritableRelocInfo, WritableRelocIterator,
};
use crate::src::codegen::x64::assembler_x64::{Assembler, NO_SAFEPOINT_TABLE};
use crate::src::codegen::x64::constants_x64::MAX_PC_RELATIVE_CODE_RANGE_IN_MB;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::JAVA_SCRIPT_CALL_CODE_START_REGISTER;
use crate::src::common::code_memory_access::{JitAllocationType, ThreadIsolation, WritableJitAllocation};
use crate::src::compiler::code_assembler::{BuiltinCompilationScheduler, CodeAssemblerState};
use crate::src::compiler::pipeline::Pipeline;
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, handle};
use crate::src::heap::factory::CodeBuilder;
use crate::src::heap::heap::Heap;
use crate::src::init::setup_isolate::SetupIsolateDelegate;
use crate::src::interpreter::bytecode_operands::OperandScale;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::interpreter::interpreter_generator::generate_bytecode_handler;
use crate::src::objects::casting::{CastTraitsImpl, is, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::objects::{CastTraitsCode, Object, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;
#[cfg(feature = "dchecks")]
use crate::{src::base::thread_id::ThreadId, src::interpreter::bytecodes::Bytecodes};

pub unsafe fn get_profile_for_builtin(id: Builtin, name: *const i8) -> *const ProfileDataFromFile {
    ProfileDataFromFile::try_read(name)
}

pub const BUFFER_SIZE: i32 = 128 * KB;

pub unsafe fn builtin_assembler_options(isolate: *mut Isolate, builtin: Builtin) -> AssemblerOptions {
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
    if !Isolate::is_generating_embedded_builtins(isolate) {
        return options;
    }
    let code_region = Heap::code_region(Isolate::heap_mut(isolate));
    let pc_relative_calls_fit_in_code_range = !(*code_region).is_empty()
        && ceil_2(((*code_region).size() / MB as usize) as f32) <= MAX_PC_RELATIVE_CODE_RANGE_IN_MB as f32;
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

pub unsafe fn build_placeholder(isolate: *mut Isolate, builtin: Builtin) -> DirectHandle<Code> {
    rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
    rt::local!(buffer, [u8; BUFFER_SIZE as usize]);
    rt::object!(
        masm = MacroAssembler::construct(
            isolate,
            CodeObjectRequired::new(true),
            external_assembler_buffer(buffer as *mut rt::c_void, BUFFER_SIZE)
        )
    );
    rt::dcheck!(!MacroAssemblerBase::has_frame(masm as *const MacroAssemblerBase));
    {
        let _frame_scope = rt::scoped(FrameScope::new(masm, StackFrame::NO_FRAME_TYPE));
        // The contents of placeholder don't matter, as long as they don't create
        // embedded constants or external references.
        MacroAssembler::move_smi(masm, JAVA_SCRIPT_CALL_CODE_START_REGISTER, Smi::zero());
        MacroAssembler::call(masm, JAVA_SCRIPT_CALL_CODE_START_REGISTER);
    }
    let mut desc = CodeDesc::new();
    Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
    let code: Handle<Code> = {
        rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::BUILTIN));
        CodeBuilder::build(CodeBuilder::set_builtin(
            CodeBuilder::set_self_reference(
                t,
                Handle::from_handle(MacroAssemblerBase::code_object(masm as *const MacroAssemblerBase)),
            ),
            builtin,
        ))
    };
    DirectHandle::from_handle(HandleScope::close_and_escape::<_, Tagged<Code>>(&raw mut scope, code))
}

#[inline(never)]
pub unsafe fn build_with_macro_assembler(
    isolate: *mut Isolate,
    builtin: Builtin,
    generator: Option<unsafe fn(*mut MacroAssembler)>,
    s_name: *const i8,
) -> Tagged<Code> {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(buffer, [u8; BUFFER_SIZE as usize]);
    rt::object!(
        masm = MacroAssembler::construct_assembler_options(
            isolate,
            &builtin_assembler_options(isolate, builtin),
            CodeObjectRequired::new(true),
            external_assembler_buffer(buffer as *mut rt::c_void, BUFFER_SIZE)
        )
    );
    MacroAssemblerBase::set_builtin(masm as *mut MacroAssemblerBase, builtin);
    rt::dcheck!(!MacroAssemblerBase::has_frame(masm as *const MacroAssemblerBase));
    MacroAssembler::code_entry(masm);
    rt::known(generator)(masm);
    let mut handler_table_offset: i32 = 0;
    // js_entry builtins are a special case and need to generate a handler table.
    rt::dcheck!(Builtins::KindOf(builtin::JSEntry) == Builtins::ASM);
    rt::dcheck!(Builtins::KindOf(builtin::JSConstructEntry) == Builtins::ASM);
    rt::dcheck!(Builtins::KindOf(builtin::JSRunMicrotasksEntry) == Builtins::ASM);
    if Builtins::IsJSEntryVariant(builtin) {
        handler_table_offset = HandlerTable::emit_return_table_start(masm as *mut Assembler);
        HandlerTable::emit_return_entry(
            masm as *mut Assembler,
            0,
            Builtins::js_entry_handler_offset(Isolate::builtins(isolate)),
        );
    }
    if builtin == builtin::WasmReturnPromiseOnSuspendAsm {
        handler_table_offset = HandlerTable::emit_return_table_start(masm as *mut Assembler);
        HandlerTable::emit_return_entry(
            masm as *mut Assembler,
            0,
            Builtins::jspi_prompt_handler_offset(Isolate::builtins(isolate)),
        );
    }
    let mut desc = CodeDesc::new();
    Assembler::get_code_with_safepoint_table_builder(
        masm as *mut Assembler,
        Isolate::main_thread_local_isolate(isolate),
        &raw mut desc,
        *NO_SAFEPOINT_TABLE.p(),
        handler_table_offset,
    );
    let mut parameter_count: i32 = 0;
    if builtin == builtin::WasmResume || builtin == builtin::WasmReject {
        parameter_count = Builtins::GetFormalParameterCount(builtin);
    }
    let code: DirectHandle<Code> = {
        rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::BUILTIN));
        DirectHandle::from_handle(CodeBuilder::build(CodeBuilder::set_parameter_count(
            CodeBuilder::set_builtin(
                CodeBuilder::set_self_reference(
                    t,
                    Handle::from_handle(MacroAssemblerBase::code_object(masm as *const MacroAssemblerBase)),
                ),
                builtin,
            ),
            parameter_count as u16,
        )))
    };
    code.deref()
}

pub unsafe fn build_adaptor(
    isolate: *mut Isolate,
    builtin: Builtin,
    builtin_address: usize,
    name: *const i8,
) -> Tagged<Code> {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(buffer, [u8; BUFFER_SIZE as usize]);
    rt::object!(
        masm = MacroAssembler::construct_assembler_options(
            isolate,
            &builtin_assembler_options(isolate, builtin),
            CodeObjectRequired::new(true),
            external_assembler_buffer(buffer as *mut rt::c_void, BUFFER_SIZE)
        )
    );
    MacroAssemblerBase::set_builtin(masm as *mut MacroAssemblerBase, builtin);
    rt::dcheck!(!MacroAssemblerBase::has_frame(masm as *const MacroAssemblerBase));
    let formal_parameter_count = Builtins::GetFormalParameterCount(builtin);
    Generate::Adaptor(masm, formal_parameter_count, builtin_address);
    let mut desc = CodeDesc::new();
    Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
    let code: DirectHandle<Code> = {
        rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::BUILTIN));
        DirectHandle::from_handle(CodeBuilder::build(CodeBuilder::set_parameter_count(
            CodeBuilder::set_builtin(
                CodeBuilder::set_self_reference(
                    t,
                    Handle::from_handle(MacroAssemblerBase::code_object(masm as *const MacroAssemblerBase)),
                ),
                builtin,
            ),
            formal_parameter_count as u16,
        )))
    };
    code.deref()
}

pub unsafe fn compile_js_linkage_code_stub_builtin(
    isolate: *mut Isolate,
    builtin: Builtin,
    generator: *mut function<*const __policy_storage, *mut CodeAssemblerState>,
    installer: *mut function_5<*const __policy_storage, Builtin, *mut Handle<Code>>,
    argc: i32,
    name: *const i8,
    finalize_order: i32,
    scheduler: *mut BuiltinCompilationScheduler,
) {
    // TODO(nicohartmann): Remove this once `BuildWithTurboshaftAssemblerJS` has
    // an actual use.
    rt::scoped!(unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>, job = Pipeline::new_js_linkage_code_stub_builtin_compilation_job(isolate, builtin, &mut rt::scoped(function::new_copy(generator)).0, &mut rt::scoped(function_5::new_copy(installer)).0, &builtin_assembler_options(isolate, builtin), argc, name, get_profile_for_builtin(builtin, name), finalize_order));
    BuiltinCompilationScheduler::compile_code(scheduler, isolate, unique_ptr::new_move(&raw mut job));
}

/// Builder for builtins implemented in TurboFan with call_stub linkage.
pub unsafe fn compile_cs_linkage_code_stub_builtin(
    isolate: *mut Isolate,
    builtin: Builtin,
    generator: *mut function<*const __policy_storage, *mut CodeAssemblerState>,
    installer: *mut function_5<*const __policy_storage, Builtin, *mut Handle<Code>>,
    interface_descriptor: CallDescriptors_Key,
    name: *const i8,
    finalize_order: i32,
    scheduler: *mut BuiltinCompilationScheduler,
) {
    // TODO(nicohartmann): Remove this once `BuildWithTurboshaftAssemblerCS` has
    // an actual use.
    rt::scoped!(unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>, job = Pipeline::new_cs_linkage_code_stub_builtin_compilation_job(isolate, builtin, &mut rt::scoped(function::new_copy(generator)).0, &mut rt::scoped(function_5::new_copy(installer)).0, &builtin_assembler_options(isolate, builtin), interface_descriptor, name, get_profile_for_builtin(builtin, name), finalize_order));
    BuiltinCompilationScheduler::compile_code(scheduler, isolate, unique_ptr::new_move(&raw mut job));
}

pub unsafe fn compile_bytecode_handler(
    isolate: *mut Isolate,
    builtin: Builtin,
    operand_scale: OperandScale,
    bytecode: Bytecode,
    installer: *mut function_5<*const __policy_storage, Builtin, *mut Handle<Code>>,
    finalize_order: i32,
    scheduler: *mut BuiltinCompilationScheduler,
) {
    rt::dcheck!(Bytecodes::bytecode_has_handler(bytecode, operand_scale));
    let name = Builtins::name(builtin);
    let generator = CompileBytecodeHandlerClosure { bytecode, operand_scale };
    rt::scoped!(unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>, job = {
        rt::temp!(t, function<*const __policy_storage, *mut CodeAssemblerState>);
        rt::temp!(t_2, function_5<*const __policy_storage, Builtin, *mut Handle<Code>>);
        function::<*const __policy_storage, *mut CodeAssemblerState>::construct(t.p(), generator);
        Pipeline::new_bytecode_handler_compilation_job(isolate, builtin, t.live(), {
            *t_2.p() = function_5::new_copy(installer);
            t_2.live()
        }, &builtin_assembler_options(isolate, builtin), name, get_profile_for_builtin(builtin, name), finalize_order)
    });
    BuiltinCompilationScheduler::compile_code(scheduler, isolate, unique_ptr::new_move(&raw mut job));
    // TODO(nicohartmann): Remove once it has an unconditional use.
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileBytecodeHandlerClosure {
    pub bytecode: Bytecode,
    pub operand_scale: OperandScale,
}

impl CompileBytecodeHandlerClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, state: *mut CodeAssemblerState) {
        generate_bytecode_handler(state, (*this).bytecode, (*this).operand_scale);
    }
}

rt::forward!(CompileBytecodeHandlerClosure as CallWithArgs<*mut CodeAssemblerState, ()>: call(this: *const Self, state: *mut CodeAssemblerState) = Self::call);

impl SetupIsolateDelegate {
    pub unsafe fn add_builtin(builtins: *mut Builtins, builtin: Builtin, code: Tagged<Code>) {
        // DCHECK_EQ(builtin, code->builtin_id());
        Builtins::set_code(builtins, builtin, code);
    }

    pub unsafe fn populate_with_placeholders(isolate: *mut Isolate) {
        // Fill the builtins list with placeholders. References to these placeholder
        // builtins are eventually replaced by the actual builtins. This is to
        // support circular references between builtins.
        let builtins = Isolate::builtins(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let placeholder = build_placeholder(isolate, builtin);
            Self::add_builtin(builtins, builtin, placeholder.deref());
            inc(&raw mut builtin);
        }
    }

    pub unsafe fn replace_placeholders(isolate: *mut Isolate) {
        // Replace references from all builtin code objects to placeholders.
        let builtins = Isolate::builtins(isolate);
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            {
                let code = Builtins::code(builtins, builtin);
                let istream = Code::instruction_stream(code.arrow());
                rt::object!(
                    WritableJitAllocation,
                    jit_allocation = ThreadIsolation::lookup_jit_allocation(
                        istream.base.address(),
                        InstructionStream::size(istream.arrow()) as usize,
                        JitAllocationType::InstructionStream,
                        true
                    )
                );
                let mut flush_icache = false;
                {
                    rt::local!(
                        it = WritableRelocIterator::construct(
                            jit_allocation,
                            istream,
                            Code::constant_pool(code.arrow()),
                            RELOC_MASK
                        )
                    );
                    while !RelocIteratorBase::done(it as *const RelocIteratorBase<WritableRelocInfo>) {
                        'next: {
                            let rinfo = RelocIteratorBase::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>);
                            if RelocInfo::is_code_target_mode(RelocInfo::rmode(rinfo as *const RelocInfo)) {
                                let target_code =
                                    Code::from_target_address(RelocInfo::target_address(rinfo as *mut RelocInfo));
                                // DCHECK_IMPLIES(RelocInfo::IsRelativeCodeTarget(rinfo->rmode()),
                                //     Builtins::is_isolate_independent(target_code->builtin_id()));
                                if !Code::is_builtin(target_code.arrow()) {
                                    break 'next;
                                }
                                let new_target = Builtins::code(builtins, Code::builtin_id(target_code.arrow()));
                                WritableRelocInfo::set_target_address_instruction_stream(
                                    rinfo,
                                    istream,
                                    Code::instruction_start(new_target.arrow()),
                                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                                    ICacheFlushMode::SKIP_ICACHE_FLUSH,
                                );
                            } else {
                                rt::dcheck!(RelocInfo::is_embedded_object_mode(RelocInfo::rmode(
                                    rinfo as *const RelocInfo
                                )));
                                let object = TaggedObject::from_tagged_impl(
                                    RelocInfo::target_object(rinfo as *mut RelocInfo).base,
                                );
                                if !is::<
                                    Object,
                                    _,
                                    CastTraitsImpl<Code>,
                                    CastTraitsCode,
                                    (),
                                    false,
                                    (),
                                    CastTraitsCode,
                                    (),
                                    _,
                                    _,
                                    _,
                                    _,
                                    _,
                                >(object)
                                {
                                    break 'next;
                                }
                                let target = trusted_cast::<Code, Object, _, Tagged<Code>>(object);
                                if !Code::is_builtin(target.arrow()) {
                                    break 'next;
                                }
                                let new_target = Builtins::code(builtins, Code::builtin_id(target.arrow()));
                                WritableRelocInfo::set_target_object_instruction_stream(
                                    rinfo,
                                    istream,
                                    new_target.base,
                                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                                    ICacheFlushMode::SKIP_ICACHE_FLUSH,
                                );
                            }
                            flush_icache = true;
                        }
                        RelocIteratorBase::next(it as *mut RelocIteratorBase<WritableRelocInfo>);
                    }
                }
                if flush_icache {
                    flush_instruction_cache(
                        Code::instruction_start(code.arrow()),
                        Code::instruction_size(code.arrow()) as usize,
                    );
                }
            }
            inc(&raw mut builtin);
        }
    }
}

pub const RELOC_MASK: i32 = (1 << RelocInfoMode::CODE_TARGET as i32)
    | (1 << RelocInfoMode::FULL_EMBEDDED_OBJECT as i32)
    | (1 << RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT as i32)
    | (1 << RelocInfoMode::RELATIVE_CODE_TARGET as i32);

impl SetupIsolateDelegate {
    pub unsafe fn setup_builtins_internal(isolate: *mut Isolate, compute_builtins_effects: bool) {
        let builtins = Isolate::builtins(isolate);
        rt::dcheck!(!(*builtins).initialized);
        let mut builtins_effects_analyzer: *mut BuiltinsEffectsAnalyzer = ptr::null_mut();
        if compute_builtins_effects {
            builtins_effects_analyzer = BuiltinsEffectsAnalyzer::setup(isolate);
        }
        if !V8_FLAGS.dump_builtins_hashes_to_file.to_value().is_null() {
            // Create an empty file.
            {
                rt::temp!(t, ofstream);
                ofstream::construct_with_c_str(
                    t.p(),
                    V8_FLAGS.dump_builtins_hashes_to_file.to_value(),
                    ios_base::TRUNC,
                );
                t.live();
            }
        }
        Self::populate_with_placeholders(isolate);
        // Create a scope for the handles in the builtins.
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Generated builtins are temporarily stored in this array to avoid data races
        // on the isolate's builtin table.
        rt::local!(generated_builtins, [Handle<Code>; crate::builtin_definitions::COUNT as usize]);
        rt::construct_array(generated_builtins as *mut Handle<Code>, rt::len(generated_builtins), |e_2| {
            *e_2 = Handle::<Code>::new()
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
                *(generated_builtins as *mut Handle<Code>).offset(Builtins::ToInt(builtin) as isize) =
                    handle::<Code, Tagged<Code>>(code, isolate);
                builtins_built_without_job_count = builtins_built_without_job_count.wrapping_add(1);
            }
            inc(&raw mut builtin);
        }
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let name = Builtins::name(builtin);
            match Builtins::KindOf(builtin) {
                Builtins::TFJ => {
                    {
                        rt::temp!(t, function<*const __policy_storage, *mut CodeAssemblerState>);
                        rt::temp!(t_2, function_5<*const __policy_storage, Builtin, *mut Handle<Code>>);
                        compile_js_linkage_code_stub_builtin(
                            isolate,
                            builtin,
                            {
                                function::<*const __policy_storage, *mut CodeAssemblerState>::construct_2::<
                                    Option<unsafe fn(*mut CodeAssemblerState)>,
                                    Option<unsafe fn(*mut CodeAssemblerState)>,
                                >(
                                    t.p(), crate::builtin_generators::ForCodeAssembler(builtin)
                                );
                                t.live()
                            },
                            {
                                function_5::<*const __policy_storage, Builtin, *mut Handle<Code>>::construct(
                                    t_2.p(),
                                    install_generated_builtin,
                                );
                                t_2.live()
                            },
                            crate::builtin_table::ParameterCount(builtin),
                            name,
                            job_creation_order,
                            &raw mut scheduler,
                        );
                    }
                    job_creation_order = job_creation_order.wrapping_add(1);
                }
                Builtins::TFC | Builtins::TFS | Builtins::TFH => {
                    // Return size is from the provided CallInterfaceDescriptor. For
                    // generic TF builtins (stub linkage) and IC builtins/handlers, it is
                    // always 1.
                    {
                        rt::temp!(t, function<*const __policy_storage, *mut CodeAssemblerState>);
                        rt::temp!(t_2, function_5<*const __policy_storage, Builtin, *mut Handle<Code>>);
                        compile_cs_linkage_code_stub_builtin(
                            isolate,
                            builtin,
                            {
                                function::<*const __policy_storage, *mut CodeAssemblerState>::construct_2::<
                                    Option<unsafe fn(*mut CodeAssemblerState)>,
                                    Option<unsafe fn(*mut CodeAssemblerState)>,
                                >(
                                    t.p(), crate::builtin_generators::ForCodeAssembler(builtin)
                                );
                                t.live()
                            },
                            {
                                function_5::<*const __policy_storage, Builtin, *mut Handle<Code>>::construct(
                                    t_2.p(),
                                    install_generated_builtin,
                                );
                                t_2.live()
                            },
                            crate::builtin_table::Descriptor(builtin),
                            name,
                            job_creation_order,
                            &raw mut scheduler,
                        );
                    }
                    job_creation_order = job_creation_order.wrapping_add(1);
                }
                Builtins::BCH => {
                    {
                        rt::temp!(t, function_5<*const __policy_storage, Builtin, *mut Handle<Code>>);
                        compile_bytecode_handler(
                            isolate,
                            builtin,
                            crate::builtin_table::OperandScaleOf(builtin),
                            crate::builtin_table::BytecodeOf(builtin),
                            {
                                function_5::<*const __policy_storage, Builtin, *mut Handle<Code>>::construct(
                                    t.p(),
                                    install_generated_builtin,
                                );
                                t.live()
                            },
                            job_creation_order,
                            &raw mut scheduler,
                        );
                    }
                    job_creation_order = job_creation_order.wrapping_add(1);
                }
                _ => {}
            }
            inc(&raw mut builtin);
        }
        BuiltinCompilationScheduler::await_and_finalize_current_batch(&raw mut scheduler, isolate);
        let _cmp = cmp_eq_impl_i32(
            crate::builtin_definitions::COUNT,
            builtins_built_without_job_count
                .wrapping_add(BuiltinCompilationScheduler::builtins_installed_count(&raw const scheduler)),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"Builtins::kBuiltinCount == builtins_built_without_job_count + scheduler.builtins_installed_count()"
        );
        if compute_builtins_effects {
            rt::dcheck!(!builtins_effects_analyzer.is_null());
            BuiltinsEffectsAnalyzer::finalize(builtins_effects_analyzer);
        }
        // Add the generated builtins to the isolate.
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            Self::add_builtin(
                builtins,
                builtin,
                (*(generated_builtins as *mut Handle<Code>).offset(Builtins::ToInt(builtin) as isize)).deref(),
            );
            inc(&raw mut builtin);
        }
        Self::replace_placeholders(isolate);
        Builtins::MarkInitialized(builtins);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetupBuiltinsInternalClosure {
    pub generated_builtins: *mut [Handle<Code>; crate::builtin_definitions::COUNT as usize],
    pub isolate: *mut Isolate,
}

impl SetupBuiltinsInternalClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, builtin: Builtin, code: Handle<Code>) {
        rt::dcheck!(ThreadId::current().eq(Isolate::thread_id((*this).isolate)));
        *((*this).generated_builtins as *mut Handle<Code>).offset(Builtins::ToInt(builtin) as isize) = code;
    }
}

rt::forward!(SetupBuiltinsInternalClosure as Call<Builtin, Handle<Code>>: call(this: *const Self, builtin: Builtin, code: Handle<Code>) = Self::call);
