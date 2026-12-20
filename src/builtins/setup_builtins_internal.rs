// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/setup-builtins-internal.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{KB, MB};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_fn_101aa, __policy_storage};
use crate::lib::__math::rounding_functions::__math_ceil_f32_c1fa4;
use crate::lib::__memory::unique_ptr::unique_ptr_TurbofanCompilationJob;
use crate::lib::fstream::ofstream;
use crate::lib::ios::ios_base;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins, Generate, op_inc};
use crate::src::builtins::builtins_effects_analyzer::BuiltinsEffectsAnalyzer;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::{AssemblerOptions, ExternalAssemblerBuffer, builtin_call_jump_mode};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::flush_instruction_cache::FlushInstructionCache;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::interface_descriptors::CallDescriptors_Key;
use crate::src::codegen::macro_assembler::FrameScope;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::reloc_info::{
    RelocInfo, RelocIteratorBase, SKIP_ICACHE_FLUSH, WritableRelocInfo, WritableRelocIterator,
};
use crate::src::codegen::x64::assembler_x64::{Assembler, Assembler_kNoSafepointTable};
use crate::src::codegen::x64::constants_x64::kMaxPCRelativeCodeRangeInMB;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::kJavaScriptCallCodeStartRegister;
use crate::src::common::code_memory_access::{ThreadIsolation, WritableJitAllocation, thread_isolation_jit_allocation_type};
use crate::src::compiler::code_assembler::{CodeAssemblerState, CodeAssembler_BuiltinCompilationScheduler};
use crate::src::compiler::pipeline::Pipeline;
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::heap::factory::Factory_CodeBuilder;
use crate::src::heap::heap::Heap;
use crate::src::init::setup_isolate::SetupIsolateDelegate;
use crate::src::interpreter::bytecode_operands::OperandScale;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::interpreter::interpreter_generator::GenerateBytecodeHandler;
use crate::src::objects::casting::{Is_Code_Object, internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;

pub unsafe fn GetProfileForBuiltin(id: Builtin, name: *const i8) -> *const ProfileDataFromFile {
    ProfileDataFromFile::TryRead(name)
}

pub const kBufferSize: i32 = 128 * KB;

pub unsafe fn BuiltinAssemblerOptions(isolate: *mut Isolate, builtin: Builtin) -> AssemblerOptions {
    let mut options = AssemblerOptions::Default_(isolate);
    rt::check!(!options.isolate_independent_code, V8_Fatal, c"!options.isolate_independent_code");
    rt::check!(!options.collect_win64_unwind_info, V8_Fatal, c"!options.collect_win64_unwind_info");
    // V8_ENABLE_DRUMBRAKE
    if BuiltinLookup::IsWasmBuiltinId(builtin)
        || builtin == builtin::JSToWasmWrapper
        || builtin == builtin::JSToWasmHandleReturns
        || builtin == builtin::WasmReturnPromiseOnSuspendAsm
        || builtin == builtin::JSToWasmStressSwitchStacksAsm
        || builtin == builtin::WasmToJsWrapperCSA
    {
        options.is_wasm = true;
    }
    if !Isolate::IsGeneratingEmbeddedBuiltins(isolate) {
        return options;
    }
    let code_region = Heap::code_region(Isolate::heap(isolate));
    let pc_relative_calls_fit_in_code_range = !(*code_region).is_empty()
        && __math_ceil_f32_c1fa4(((*code_region).size() / MB as usize) as f32) <= kMaxPCRelativeCodeRangeInMB as f32;
    // Mksnapshot ensures that the code range is small enough to guarantee that
    // PC-relative call/jump instructions can be used for builtin to builtin
    // calls/tail calls. The embedded builtins blob generator also ensures that.
    // However, there are serializer tests, where we force isolate creation at
    // runtime and at this point, Code space isn't restricted to a
    // size s.t. PC-relative calls may be used. So, we fall back to an indirect
    // mode.
    options.use_pc_relative_calls_and_jumps_for_mksnapshot = pc_relative_calls_fit_in_code_range;
    options.builtin_call_jump_mode = builtin_call_jump_mode::kForMksnapshot;
    options.isolate_independent_code = true;
    options.collect_win64_unwind_info = true;
    if builtin == builtin::InterpreterEntryTrampolineForProfiling {
        // InterpreterEntryTrampolineForProfiling must be generated in a position
        // independent way because it might be necessary to create a copy of the
        // builtin in the code space if the v8_flags.interpreted_frames_native_stack
        // is enabled.
        options.builtin_call_jump_mode = builtin_call_jump_mode::kIndirect;
    }
    options
}

pub unsafe fn BuildPlaceholder(isolate: *mut Isolate, builtin: Builtin) -> DirectHandle<Code> {
    let mut scope = HandleScope::new(isolate);
    let _scope = rt::guard(&raw mut scope);
    rt::local!(buffer, [u8; kBufferSize as usize]);
    rt::local!(masm, MacroAssembler);
    MacroAssembler::ctor(
        masm,
        isolate,
        StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
        ExternalAssemblerBuffer(buffer as *mut rt::c_void, kBufferSize),
    );
    let _masm = rt::guard(masm);
    {
        let _frame_scope = rt::scoped(FrameScope::new(masm, StackFrame::NO_FRAME_TYPE, SourceLocation::new()));
        // The contents of placeholder don't matter, as long as they don't create
        // embedded constants or external references.
        MacroAssembler::Move_Register_Tagged_Smi(masm, kJavaScriptCallCodeStartRegister, Smi::zero());
        MacroAssembler::Call_Register(masm, kJavaScriptCallCodeStartRegister);
    }
    let mut desc = CodeDesc::new();
    Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
    let code: Handle<Code> = {
        rt::local!(t_1, Factory_CodeBuilder);
        Factory_CodeBuilder::ctor(t_1, isolate, &raw const desc, code_kind::BUILTIN);
        Factory_CodeBuilder::Build(Factory_CodeBuilder::set_builtin(
            Factory_CodeBuilder::set_self_reference(
                t_1,
                Handle::<Object>::new_T_172::<HeapObject>(MacroAssemblerBase::CodeObject(
                    masm as *const MacroAssemblerBase,
                )),
            ),
            builtin,
        ))
    };
    DirectHandle::<Code>::internal_new_T_674_f08ef(HandleScope::internal_CloseAndEscape_T_254_d0f9d::<Code>(
        &raw mut scope,
        code,
    ))
}

#[inline(never)]
pub unsafe fn BuildWithMacroAssembler(
    isolate: *mut Isolate,
    builtin: Builtin,
    generator: Option<unsafe fn(*mut MacroAssembler)>,
    s_name: *const i8,
) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(buffer, [u8; kBufferSize as usize]);
    rt::local!(masm, MacroAssembler);
    MacroAssembler::ctor_AssemblerOptions_ref(
        masm,
        isolate,
        &BuiltinAssemblerOptions(isolate, builtin),
        StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
        ExternalAssemblerBuffer(buffer as *mut rt::c_void, kBufferSize),
    );
    let _masm = rt::guard(masm);
    MacroAssemblerBase::set_builtin(masm as *mut MacroAssemblerBase, builtin);
    MacroAssembler::CodeEntry(masm);
    rt::known(generator)(masm);
    let mut handler_table_offset: i32 = 0;
    // JSEntry builtins are a special case and need to generate a handler table.
    if Builtins::IsJSEntryVariant(builtin) {
        handler_table_offset = HandlerTable::EmitReturnTableStart(masm as *mut Assembler);
        HandlerTable::EmitReturnEntry(
            masm as *mut Assembler,
            0,
            Builtins::js_entry_handler_offset(Isolate::builtins(isolate)),
        );
    }
    if builtin == builtin::WasmReturnPromiseOnSuspendAsm {
        handler_table_offset = HandlerTable::EmitReturnTableStart(masm as *mut Assembler);
        HandlerTable::EmitReturnEntry(
            masm as *mut Assembler,
            0,
            Builtins::jspi_prompt_handler_offset(Isolate::builtins(isolate)),
        );
    }
    let mut desc = CodeDesc::new();
    Assembler::GetCode_LocalIsolate_ptr_CodeDesc_ptr_SafepointTableBui(
        masm as *mut Assembler,
        Isolate::main_thread_local_isolate(isolate),
        &raw mut desc,
        *Assembler_kNoSafepointTable.p(),
        handler_table_offset,
    );
    let mut parameter_count: i32 = 0;
    if builtin == builtin::WasmResume || builtin == builtin::WasmReject {
        parameter_count = Builtins::GetFormalParameterCount(builtin);
    }
    let code: DirectHandle<Code> = {
        rt::local!(t_1, Factory_CodeBuilder);
        Factory_CodeBuilder::ctor(t_1, isolate, &raw const desc, code_kind::BUILTIN);
        DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(
            Factory_CodeBuilder::set_parameter_count(
                Factory_CodeBuilder::set_builtin(
                    Factory_CodeBuilder::set_self_reference(
                        t_1,
                        Handle::<Object>::new_T_172::<HeapObject>(MacroAssemblerBase::CodeObject(
                            masm as *const MacroAssemblerBase,
                        )),
                    ),
                    builtin,
                ),
                parameter_count as u16,
            ),
        ))
    };
    code.internal_op_deref_const_6bcd5()
}

pub unsafe fn BuildAdaptor(
    isolate: *mut Isolate,
    builtin: Builtin,
    builtin_address: usize,
    name: *const i8,
) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(buffer, [u8; kBufferSize as usize]);
    rt::local!(masm, MacroAssembler);
    MacroAssembler::ctor_AssemblerOptions_ref(
        masm,
        isolate,
        &BuiltinAssemblerOptions(isolate, builtin),
        StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
        ExternalAssemblerBuffer(buffer as *mut rt::c_void, kBufferSize),
    );
    let _masm = rt::guard(masm);
    MacroAssemblerBase::set_builtin(masm as *mut MacroAssemblerBase, builtin);
    let formal_parameter_count = Builtins::GetFormalParameterCount(builtin);
    Generate::Adaptor(masm, formal_parameter_count, builtin_address);
    let mut desc = CodeDesc::new();
    Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
    let code: DirectHandle<Code> = {
        rt::local!(t_1, Factory_CodeBuilder);
        Factory_CodeBuilder::ctor(t_1, isolate, &raw const desc, code_kind::BUILTIN);
        DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(
            Factory_CodeBuilder::set_parameter_count(
                Factory_CodeBuilder::set_builtin(
                    Factory_CodeBuilder::set_self_reference(
                        t_1,
                        Handle::<Object>::new_T_172::<HeapObject>(MacroAssemblerBase::CodeObject(
                            masm as *const MacroAssemblerBase,
                        )),
                    ),
                    builtin,
                ),
                formal_parameter_count as u16,
            ),
        ))
    };
    code.internal_op_deref_const_6bcd5()
}

pub unsafe fn CompileJSLinkageCodeStubBuiltin(
    isolate: *mut Isolate,
    builtin: Builtin,
    generator: *mut __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>,
    installer: *mut __Cr_function_fn_101aa,
    argc: i32,
    name: *const i8,
    finalize_order: i32,
    scheduler: *mut CodeAssembler_BuiltinCompilationScheduler,
) {
    // TODO(nicohartmann): Remove this once `BuildWithTurboshaftAssemblerJS` has
    // an actual use.
    let mut job = Pipeline::NewJSLinkageCodeStubBuiltinCompilationJob(
        isolate,
        builtin,
        &mut rt::scoped(
            __Cr_function_703b7::<*const __policy_storage, *mut CodeAssemblerState>::__Cr_new_function_fn_ref_8ca9c(
                generator,
            ),
        )
        .0,
        &mut rt::scoped(__Cr_function_fn_101aa::__Cr_new_function_fn_ref_bbfc4(installer)).0,
        &BuiltinAssemblerOptions(isolate, builtin),
        argc,
        name,
        GetProfileForBuiltin(builtin, name),
        finalize_order,
    );
    let _job = rt::guard(&raw mut job);
    CodeAssembler_BuiltinCompilationScheduler::CompileCode(
        scheduler,
        isolate,
        unique_ptr_TurbofanCompilationJob::new(&raw mut job),
    );
}

/// Builder for builtins implemented in TurboFan with CallStub linkage.
pub unsafe fn CompileCSLinkageCodeStubBuiltin(
    isolate: *mut Isolate,
    builtin: Builtin,
    generator: *mut __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>,
    installer: *mut __Cr_function_fn_101aa,
    interface_descriptor: CallDescriptors_Key,
    name: *const i8,
    finalize_order: i32,
    scheduler: *mut CodeAssembler_BuiltinCompilationScheduler,
) {
    // TODO(nicohartmann): Remove this once `BuildWithTurboshaftAssemblerCS` has
    // an actual use.
    let mut job = Pipeline::NewCSLinkageCodeStubBuiltinCompilationJob(
        isolate,
        builtin,
        &mut rt::scoped(
            __Cr_function_703b7::<*const __policy_storage, *mut CodeAssemblerState>::__Cr_new_function_fn_ref_8ca9c(
                generator,
            ),
        )
        .0,
        &mut rt::scoped(__Cr_function_fn_101aa::__Cr_new_function_fn_ref_bbfc4(installer)).0,
        &BuiltinAssemblerOptions(isolate, builtin),
        interface_descriptor,
        name,
        GetProfileForBuiltin(builtin, name),
        finalize_order,
    );
    let _job = rt::guard(&raw mut job);
    CodeAssembler_BuiltinCompilationScheduler::CompileCode(
        scheduler,
        isolate,
        unique_ptr_TurbofanCompilationJob::new(&raw mut job),
    );
}

pub unsafe fn CompileBytecodeHandler(
    isolate: *mut Isolate,
    builtin: Builtin,
    operand_scale: OperandScale,
    bytecode: Bytecode,
    installer: *mut __Cr_function_fn_101aa,
    finalize_order: i32,
    scheduler: *mut CodeAssembler_BuiltinCompilationScheduler,
) {
    let name = Builtins::name(builtin);
    let generator = CompileBytecodeHandler_Lambda { bytecode, operand_scale };
    let mut job: unique_ptr_TurbofanCompilationJob = {
        rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>);
        rt::temp!(t_2, __Cr_function_fn_101aa);
        __Cr_function_703b7::<*const __policy_storage, *mut CodeAssemblerState>::__Cr_ctor_Lambda_void_Lambda_647_a6f40(
            t_1.p(),
            generator,
        );
        Pipeline::NewBytecodeHandlerCompilationJob(
            isolate,
            builtin,
            t_1.live(),
            {
                *t_2.p() = __Cr_function_fn_101aa::__Cr_new_function_fn_ref_bbfc4(installer);
                t_2.live()
            },
            &BuiltinAssemblerOptions(isolate, builtin),
            name,
            GetProfileForBuiltin(builtin, name),
            finalize_order,
        )
    };
    let _job = rt::guard(&raw mut job);
    CodeAssembler_BuiltinCompilationScheduler::CompileCode(
        scheduler,
        isolate,
        unique_ptr_TurbofanCompilationJob::new(&raw mut job),
    );
    // TODO(nicohartmann): Remove once it has an unconditional use.
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileBytecodeHandler_Lambda {
    pub bytecode: Bytecode,
    pub operand_scale: OperandScale,
}

impl CompileBytecodeHandler_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, state: *mut CodeAssemblerState) {
        GenerateBytecodeHandler(state, (*this).bytecode, (*this).operand_scale);
    }
}

impl SetupIsolateDelegate {
    pub unsafe fn AddBuiltin(
        builtins: *mut Builtins,
        builtin: Builtin,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    ) {
        Builtins::set_code(builtins, builtin, code);
    }

    pub unsafe fn PopulateWithPlaceholders(isolate: *mut Isolate) {
        // Fill the builtins list with placeholders. References to these placeholder
        // builtins are eventually replaced by the actual builtins. This is to
        // support circular references between builtins.
        let builtins = Isolate::builtins(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let placeholder = BuildPlaceholder(isolate, builtin);
            Self::AddBuiltin(builtins, builtin, placeholder.internal_op_deref_const_6bcd5());
            op_inc(&raw mut builtin);
        }
    }

    pub unsafe fn ReplacePlaceholders(isolate: *mut Isolate) {
        // Replace references from all builtin code objects to placeholders.
        let builtins = Isolate::builtins(isolate);
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            {
                let code = Builtins::code(builtins, builtin);
                let istream = Code::instruction_stream(code.op_arrow());
                rt::local!(jit_allocation, WritableJitAllocation);
                ThreadIsolation::LookupJitAllocation(
                    jit_allocation,
                    istream.base.address(),
                    InstructionStream::Size(istream.op_arrow()) as usize,
                    thread_isolation_jit_allocation_type::kInstructionStream,
                    true,
                );
                let _jit_allocation = rt::guard(jit_allocation);
                let mut flush_icache = false;
                {
                    rt::local!(it, WritableRelocIterator);
                    WritableRelocIterator::ctor(
                        it,
                        jit_allocation,
                        istream,
                        Code::constant_pool(code.op_arrow()),
                        SetupIsolateDelegate_ReplacePlaceholders_kRelocMask,
                    );
                    while !RelocIteratorBase::<WritableRelocInfo>::done(
                        it as *const RelocIteratorBase<WritableRelocInfo>,
                    ) {
                        'next: {
                            let rinfo = RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                it as *mut RelocIteratorBase<WritableRelocInfo>,
                            );
                            if RelocInfo::IsCodeTargetMode(RelocInfo::rmode(rinfo as *const RelocInfo)) {
                                let target_code =
                                    Code::FromTargetAddress(RelocInfo::target_address(rinfo as *mut RelocInfo));
                                if !Code::is_builtin(target_code.op_arrow()) {
                                    break 'next;
                                }
                                let new_target = Builtins::code(builtins, Code::builtin_id(target_code.op_arrow()));
                                WritableRelocInfo::set_target_address_Tagged_InstructionStream(
                                    rinfo,
                                    istream,
                                    Code::instruction_start(new_target.op_arrow()),
                                    UPDATE_WRITE_BARRIER,
                                    SKIP_ICACHE_FLUSH,
                                );
                            } else {
                                let object = Tagged_Object::new_TaggedImpl_1_usize(
                                    RelocInfo::target_object(rinfo as *mut RelocInfo).base,
                                );
                                if !Is_Code_Object(object) {
                                    break 'next;
                                }
                                let target = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<Code>(
                                    object,
                                    SourceLocation::CurrentIfDebug(),
                                );
                                if !Code::is_builtin(target.op_arrow()) {
                                    break 'next;
                                }
                                let new_target = Builtins::code(builtins, Code::builtin_id(target.op_arrow()));
                                WritableRelocInfo::set_target_object_Tagged_InstructionStream(
                                    rinfo,
                                    istream,
                                    new_target.base,
                                    UPDATE_WRITE_BARRIER,
                                    SKIP_ICACHE_FLUSH,
                                );
                            }
                            flush_icache = true;
                        }
                        RelocIteratorBase::<WritableRelocInfo>::internal_next_5a58e(
                            it as *mut RelocIteratorBase<WritableRelocInfo>,
                        );
                    }
                }
                if flush_icache {
                    FlushInstructionCache(
                        Code::instruction_start(code.op_arrow()),
                        Code::instruction_size(code.op_arrow()) as usize,
                    );
                }
            }
            op_inc(&raw mut builtin);
        }
    }
}

pub const SetupIsolateDelegate_ReplacePlaceholders_kRelocMask: i32 = 30;

impl SetupIsolateDelegate {
    pub unsafe fn SetupBuiltinsInternal(isolate: *mut Isolate, compute_builtins_effects: bool) {
        let builtins = Isolate::builtins(isolate);
        let mut builtins_effects_analyzer: *mut BuiltinsEffectsAnalyzer =
            std::ptr::null_mut::<BuiltinsEffectsAnalyzer>();
        if compute_builtins_effects {
            builtins_effects_analyzer = BuiltinsEffectsAnalyzer::Setup(isolate);
        }
        if !(*v8_flags.p()).dump_builtins_hashes_to_file.to_i8_ptr().is_null() {
            // Create an empty file.
            {
                rt::temp!(t_1, ofstream);
                ofstream::ctor_i8_ptr(
                    t_1.p(),
                    (*v8_flags.p()).dump_builtins_hashes_to_file.to_i8_ptr(),
                    ios_base::trunc,
                );
                t_1.live();
            }
        }
        Self::PopulateWithPlaceholders(isolate);
        // Create a scope for the handles in the builtins.
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Generated builtins are temporarily stored in this array to avoid data races
        // on the isolate's builtin table.
        rt::local!(generated_builtins, [Handle<Code>; crate::builtin_definitions::COUNT as usize]);
        rt::construct_array(generated_builtins as *mut Handle<Code>, rt::len(generated_builtins), |e_2| {
            *e_2 = Handle::<Code>::new()
        });
        let install_generated_builtin =
            SetupIsolateDelegate_SetupBuiltinsInternal_Lambda { generated_builtins, isolate };
        let mut builtins_built_without_job_count: i32 = 0;
        let mut job_creation_order: i32 = 0;
        let mut scheduler = CodeAssembler_BuiltinCompilationScheduler::new();
        let _scheduler = rt::guard(&raw mut scheduler);
        let mut code = internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
        // Build all builtins without jobs first. When concurrent builtin generation
        // is enabled, allocations needs to be deterministic. Having main-thread
        // generated builtins in the middle of the list breaks determinism.
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            'next: {
                let name = Builtins::name(builtin);
                match Builtins::KindOf(builtin) {
                    Builtins::CPP => {
                        code = BuildAdaptor(isolate, builtin, Builtins::CppEntryOf(builtin), name);
                    }
                    Builtins::ASM => {
                        code = BuildWithMacroAssembler(
                            isolate,
                            builtin,
                            crate::builtin_generators::ForMacroAssembler(builtin),
                            name,
                        );
                    }
                    _ => break 'next,
                }
                *(generated_builtins as *mut Handle<Code>).offset(Builtins::ToInt(builtin) as isize) =
                    internal_handle_T_Isolate_ptr_72_3c72b::<Code>(code, isolate);
                builtins_built_without_job_count = builtins_built_without_job_count.wrapping_add(1);
            }
            op_inc(&raw mut builtin);
        }
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let name = Builtins::name(builtin);
            match Builtins::KindOf(builtin) {
                Builtins::TFJ => {
                    {
                        rt::temp!(t_3, __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>);
                        rt::temp!(t_4, __Cr_function_fn_101aa);
                        CompileJSLinkageCodeStubBuiltin(
                            isolate,
                            builtin,
                            {
                                __Cr_function_703b7::<*const __policy_storage, *mut CodeAssemblerState>::__Cr_ctor_fn_void_fn_647_2003f(t_3.p(), crate::builtin_generators::ForCodeAssembler(builtin));
                                t_3.live()
                            },
                            {
                                __Cr_function_fn_101aa::__Cr_ctor_Lambda_void_Lambda_647_044d2(
                                    t_4.p(),
                                    install_generated_builtin,
                                );
                                t_4.live()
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
                        rt::temp!(t_5, __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>);
                        rt::temp!(t_6, __Cr_function_fn_101aa);
                        CompileCSLinkageCodeStubBuiltin(
                            isolate,
                            builtin,
                            {
                                __Cr_function_703b7::<*const __policy_storage, *mut CodeAssemblerState>::__Cr_ctor_fn_void_fn_647_2003f(t_5.p(), crate::builtin_generators::ForCodeAssembler(builtin));
                                t_5.live()
                            },
                            {
                                __Cr_function_fn_101aa::__Cr_ctor_Lambda_void_Lambda_647_044d2(
                                    t_6.p(),
                                    install_generated_builtin,
                                );
                                t_6.live()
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
                        rt::temp!(t_7, __Cr_function_fn_101aa);
                        CompileBytecodeHandler(
                            isolate,
                            builtin,
                            crate::builtin_table::OperandScaleOf(builtin),
                            crate::builtin_table::BytecodeOf(builtin),
                            {
                                __Cr_function_fn_101aa::__Cr_ctor_Lambda_void_Lambda_647_044d2(
                                    t_7.p(),
                                    install_generated_builtin,
                                );
                                t_7.live()
                            },
                            job_creation_order,
                            &raw mut scheduler,
                        );
                    }
                    job_creation_order = job_creation_order.wrapping_add(1);
                }
                _ => {}
            }
            op_inc(&raw mut builtin);
        }
        CodeAssembler_BuiltinCompilationScheduler::AwaitAndFinalizeCurrentBatch(&raw mut scheduler, isolate);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            crate::builtin_definitions::COUNT,
            builtins_built_without_job_count.wrapping_add(
                CodeAssembler_BuiltinCompilationScheduler::builtins_installed_count(&raw const scheduler),
            ),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"Builtins::kBuiltinCount == builtins_built_without_job_count + scheduler.builtins_installed_count()"
        );
        if compute_builtins_effects {
            BuiltinsEffectsAnalyzer::Finalize(builtins_effects_analyzer);
        }
        // Add the generated builtins to the isolate.
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            Self::AddBuiltin(
                builtins,
                builtin,
                (*(generated_builtins as *mut Handle<Code>).offset(Builtins::ToInt(builtin) as isize))
                    .internal_op_deref_const_a21ff(),
            );
            op_inc(&raw mut builtin);
        }
        Self::ReplacePlaceholders(isolate);
        Builtins::MarkInitialized(builtins);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetupIsolateDelegate_SetupBuiltinsInternal_Lambda {
    pub generated_builtins: *mut [Handle<Code>; crate::builtin_definitions::COUNT as usize],
    pub isolate: *mut Isolate,
}

impl SetupIsolateDelegate_SetupBuiltinsInternal_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, builtin: Builtin, code: Handle<Code>) {
        *((*this).generated_builtins as *mut Handle<Code>).offset(Builtins::ToInt(builtin) as isize) = code;
    }
}
