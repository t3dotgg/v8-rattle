// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter.cc, src/interpreter/interpreter.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, default_delete, unique_ptr};
use crate::lib::ostream::{flush_plain, ostream, print_str};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::compiler::{CompilationJobStatus, UnoptimizedCompilationJob};
use crate::src::codegen::source_position_table::RecordingMode;
use crate::src::codegen::unoptimized_compilation_info::UnoptimizedCompilationInfo;
use crate::src::common::globals::{BITS_PER_BYTE, MAX_UINT8, RELEASE_STORE};
use crate::src::copies::lib::functional::function_2;
use crate::src::copies::lib::memory::make_unique_interpreter_compilation_job;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::gen_::intl_wasm::bytecodes_builtins_list::{
    ILLEGAL_BYTECODE_HANDLER_ENCODING, NUMBER_OF_BYTECODE_HANDLERS, NUMBER_OF_WIDE_BYTECODE_HANDLERS,
    WIDE_BYTECODE_TO_BUILTINS_MAPPING,
};
use crate::src::handles::handles::{DirectHandle, Handle_2, print_shared_function_info_direct_handle};
use crate::src::heap::factory_base::Handle;
use crate::src::interpreter::bytecode_generator::BytecodeGenerator;
use crate::src::interpreter::bytecode_operands::{BytecodeOperands, ImplicitRegisterUse, OperandScale, operand_scale};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeHandlerData {
    pub bytecode: Bytecode,
    pub operand_scale: OperandScale,
    pub implicit_register_use: ImplicitRegisterUse,
    pub made_call: bool,
    pub reloaded_frame_ptr: bool,
    pub bytecode_array_valid: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Interpreter {
    pub vptr: Ptr<rt::Table>,
    pub isolate: Ptr<Isolate>,
    pub dispatch_table: [usize; Interpreter::DISPATCH_TABLE_SIZE as usize],
    pub interpreter_entry_trampoline_instruction_start: usize,
}

impl Interpreter {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<InterpreterVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn dispatch_table_address(&self) -> usize { self.dispatch_table[0].p().raw() as usize }

    #[inline]
    pub unsafe fn address_of_interpreter_entry_trampoline_instruction_start(&self) -> usize {
        self.interpreter_entry_trampoline_instruction_start.p().raw() as usize
    }

    pub const NUMBER_OF_WIDE_VARIANTS: i32 = BytecodeOperands::OPERAND_SCALE_COUNT;

    pub const DISPATCH_TABLE_SIZE: i32 = Self::NUMBER_OF_WIDE_VARIANTS * (MAX_UINT8 + 1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterVtable {
    pub destroy: unsafe fn(*mut Interpreter),
    pub delete: unsafe fn(*mut Interpreter),
}

pub static INTERPRETER_VTABLE: rt::Const<(rt::VTable<InterpreterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCompilationJob {
    pub base: UnoptimizedCompilationJob,
    pub zone: Zone,
    pub compilation_info: UnoptimizedCompilationInfo,
    pub local_isolate: Ptr<LocalIsolate>,
    pub generator: BytecodeGenerator,
}

rt::derives!(InterpreterCompilationJob, base: UnoptimizedCompilationJob);

impl InterpreterCompilationJob {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<InterpreterCompilationJobVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.generator.destroy();
        self.zone.destroy();
        UnoptimizedCompilationJob::destroy(self);
    }

    #[inline]
    pub unsafe fn generator(&self) -> Ptr<BytecodeGenerator> { self.generator.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCompilationJobVtable {
    pub destroy: unsafe fn(*mut InterpreterCompilationJob),
    pub delete: unsafe fn(*mut InterpreterCompilationJob),
    pub execute_job_impl: unsafe fn(*mut InterpreterCompilationJob) -> u32,
    pub finalize_job_impl: unsafe fn(*mut InterpreterCompilationJob, usize, *mut Isolate) -> u32,
    pub finalize_job_impl_2: unsafe fn(*mut InterpreterCompilationJob, usize, *mut LocalIsolate) -> u32,
}

pub static INTERPRETER_COMPILATION_JOB_VTABLE: rt::Const<(rt::VTable<InterpreterCompilationJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InterpreterCompilationJobVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            execute_job_impl: |p0| unsafe { (*p0).execute_job_impl() as u32 },
            finalize_job_impl: |p0, p1, p2| unsafe { (*p0).finalize_job_impl(rt::same_bytes(p1), Ptr::new(p2)) as u32 },
            finalize_job_impl_2: |p0, p1, p2| unsafe {
                (*p0).finalize_job_impl_local_isolate(rt::same_bytes(p1), Ptr::new(p2)) as u32
            },
        },
    },));

impl Interpreter {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().vptr = Ptr::new(rt::table!(INTERPRETER_VTABLE));
        self.m().isolate = isolate;
        self.m().interpreter_entry_trampoline_instruction_start = NULL_ADDRESS;
        rt::memset_inline(
            self.dispatch_table.p().cast::<rt::c_void>(),
            0i32,
            size_of::<[usize; Self::DISPATCH_TABLE_SIZE as usize]>(),
        );
    }
}

pub unsafe fn builtin_index_from_bytecode(bytecode: Bytecode, operand_scale: OperandScale) -> Builtin {
    let mut index = bytecode as i32;
    if operand_scale == operand_scale::SINGLE {
        if Bytecodes::is_short_star(bytecode) {
            index = Bytecode::FIRST_SHORT_STAR as i32;
        } else if bytecode as u8 > Bytecode::LAST_SHORT_STAR as u8 {
            // Adjust the index due to repeated handlers.
            index = index.wrapping_sub(Bytecodes::SHORT_STAR_COUNT - 1);
        }
    } else {
        // The table contains uint8_t offsets starting at 0 with
        // ILLEGAL_BYTECODE_HANDLER_ENCODING for illegal bytecode/scale combinations.
        let offset = *WIDE_BYTECODE_TO_BUILTINS_MAPPING.p().cast::<u8>().offset(index as isize);
        if offset == ILLEGAL_BYTECODE_HANDLER_ENCODING {
            return builtin::IllegalHandler;
        } else {
            index = NUMBER_OF_BYTECODE_HANDLERS + offset as i32;
            if operand_scale == operand_scale::QUADRUPLE {
                index = index.wrapping_add(NUMBER_OF_WIDE_BYTECODE_HANDLERS);
            }
        }
    }
    Builtins::FromInt(builtin::FirstBytecodeHandler.wrapping_add(index))
}

impl Interpreter {
    pub unsafe fn get_bytecode_handler(&self, bytecode: Bytecode, operand_scale: OperandScale) -> Tagged<Code> {
        let builtin = builtin_index_from_bytecode(bytecode, operand_scale);
        self.isolate.builtins().code(builtin)
    }

    /// Set the bytecode handler for |bytecode| and |operand_scale|.
    pub unsafe fn set_bytecode_handler(&self, bytecode: Bytecode, operand_scale: OperandScale, handler: Tagged<Code>) {
        // DCHECK(!handler->has_instruction_stream());
        // DCHECK(handler->kind() == CodeKind::BYTECODE_HANDLER);
        let index = Self::get_dispatch_table_index(bytecode, operand_scale);
        *self.dispatch_table.p().cast::<usize>().add(index).m() = handler.instruction_start();
    }

    /// Get dispatch table index of bytecode.
    pub unsafe fn get_dispatch_table_index(bytecode: Bytecode, operand_scale: OperandScale) -> usize {
        let index = bytecode as usize;
        index.wrapping_add(
            (BytecodeOperands::operand_scale_as_index(operand_scale) as usize).wrapping_mul(ENTRIES_PER_OPERAND_SCALE),
        )
    }
}

pub const ENTRIES_PER_OPERAND_SCALE: usize = (1u32 << BITS_PER_BYTE) as usize;

pub unsafe fn maybe_print_ast(parse_info: Ptr<ParseInfo>, compilation_info: Ptr<UnoptimizedCompilationInfo>) {
    if !FlagValues::PRINT_AST.to_value() {
        return;
    }
    rt::object!(os = StdoutStream::construct());
    rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, name = compilation_info.literal().get_debug_name());
    print_str(print_str(print_str(os.cast(), c"[generating bytecode for function: ".p()), name.get()), c"]".p())
        .shl(Some(endl_plain));
}

pub unsafe fn should_print_bytecode(shared: DirectHandle<SharedFunctionInfo>) -> bool {
    if !V8_FLAGS.print_bytecode.to_value() {
        return false;
    }
    // Checks whether function passed the filter.
    if shared.is_toplevel() {
        let filter = string_view::from_value(V8_FLAGS.print_bytecode_filter.to_value());
        filter.empty() || (filter.length() == 1 && *filter.index(0) as u8 == b'*')
    } else {
        shared.passes_filter(V8_FLAGS.print_bytecode_filter.to_value())
    }
}

impl InterpreterCompilationJob {
    pub unsafe fn construct(
        &self,
        parse_info: Ptr<ParseInfo>,
        literal: Ptr<FunctionLiteral>,
        script: Handle_2<Script>,
        allocator: Ptr<AccountingAllocator>,
        eager_inner_literals: Ptr<vector<Ptr<FunctionLiteral>, allocator<Ptr<FunctionLiteral>>>>,
        local_isolate: Ptr<LocalIsolate>,
    ) {
        self.m().vptr = Ptr::new(rt::table!(INTERPRETER_COMPILATION_JOB_VTABLE));
        *self.p().cast::<UnoptimizedCompilationJob>().m() =
            UnoptimizedCompilationJob::new(parse_info.stack_limit(), parse_info, self.compilation_info.p());
        self.m().vptr = Ptr::new(rt::table!(INTERPRETER_COMPILATION_JOB_VTABLE));
        self.zone.construct(allocator, c"InterpreterCompilationJob".p());
        self.compilation_info.construct(self.zone.p(), parse_info, literal);
        self.m().local_isolate = local_isolate;
        self.generator.construct(
            local_isolate,
            self.zone.p(),
            self.compilation_info.p(),
            parse_info.ast_string_constants(),
            eager_inner_literals,
            script,
        );
    }

    pub unsafe fn execute_job_impl(&self) -> CompilationJobStatus {
        // TODO(lpy): add support for background compilation RCS trace.
        // Print AST if flag is enabled. Note, if compiling on a background thread
        // then ASTs from different functions may be intersperse when printed.
        maybe_print_ast(self.parse_info(), self.compilation_info());
        self.local_isolate
            .park_if_on_background_and_execute_execute_job_impl_closure(ExecuteJobImplClosure { this_: self.p() });
        if self.generator().has_stack_overflow() {
            return CompilationJobStatus::FAILED;
        }
        CompilationJobStatus::SUCCEEDED
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteJobImplClosure {
    pub this_: Ptr<InterpreterCompilationJob>,
}

impl ExecuteJobImplClosure {
    #[inline]
    pub unsafe fn call(&self) { self.this_.generator().generate_bytecode(self.this_.stack_limit()); }
}

impl InterpreterCompilationJob {
    pub unsafe fn finalize_job_impl(
        &self,
        shared_info: DirectHandle<SharedFunctionInfo>,
        isolate: Ptr<Isolate>,
    ) -> CompilationJobStatus {
        self.do_finalize_job_impl(shared_info, isolate)
    }

    pub unsafe fn finalize_job_impl_local_isolate(
        &self,
        shared_info: DirectHandle<SharedFunctionInfo>,
        isolate: Ptr<LocalIsolate>,
    ) -> CompilationJobStatus {
        self.do_finalize_job_impl(shared_info, isolate)
    }
}

pub trait FinalizeBytecode<IsolateT>: Sized {
    unsafe fn finalize_bytecode(&self, isolate: Ptr<IsolateT>, script: Handle_2<Script>) -> Handle_2<BytecodeArray>;
}

pub trait FinalizeSourcePositionTable<IsolateT>: Sized {
    unsafe fn finalize_source_position_table(&self, isolate: Ptr<IsolateT>) -> DirectHandle<TrustedByteArray>;
}

impl InterpreterCompilationJob {
    pub unsafe fn do_finalize_job_impl<IsolateT: Copy>(
        &self,
        shared_info: DirectHandle<SharedFunctionInfo>,
        isolate: Ptr<IsolateT>,
    ) -> CompilationJobStatus
    where
        BytecodeGenerator: FinalizeBytecode<IsolateT> + FinalizeSourcePositionTable<IsolateT>,
        Tagged<Script>: Handle<IsolateT, Handle_2<Script>, Script>,
    {
        let mut bytecodes = self.compilation_info.bytecode_array();
        if bytecodes.base.is_null() {
            bytecodes = <BytecodeGenerator as FinalizeBytecode<IsolateT>>::finalize_bytecode(
                &self.generator(),
                isolate,
                <Tagged<Script> as Handle<IsolateT, Handle_2<Script>, Script>>::handle(
                    cast::<Script, HeapObject, _, Tagged<Script>>(shared_info.script()),
                    isolate,
                ),
            );
            if self.generator().has_stack_overflow() {
                return CompilationJobStatus::FAILED;
            }
            self.compilation_info().set_bytecode_array(bytecodes);
        }
        if matches!(self.compilation_info().source_position_recording_mode(), RecordingMode::RECORD_SOURCE_POSITIONS) {
            let source_position_table =
                <BytecodeGenerator as FinalizeSourcePositionTable<IsolateT>>::finalize_source_position_table(
                    &self.generator(),
                    isolate,
                );
            bytecodes.set_source_position_table(
                source_position_table.deref(),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if should_print_bytecode(shared_info) {
            rt::object!(os = StdoutStream::construct());
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                name = self.compilation_info().literal().get_debug_name()
            );
            print_str(
                print_shared_function_info_direct_handle(
                    print_str(
                        print_str(print_str(os.cast(), c"[generated bytecode for function: ".p()), name.get()),
                        c" (".p(),
                    ),
                    shared_info,
                ),
                c")]".p(),
            )
            .shl(Some(endl_plain));
            print_str(os.cast(), c"Bytecode length: ".p()).shl_i32(bytecodes.length()).shl(Some(endl_plain));
            bytecodes.disassemble(os.cast());
            os.cast::<ostream>().shl(Some(flush_plain));
        }
        CompilationJobStatus::SUCCEEDED
    }
}

impl Interpreter {
    /// Creates a compilation job which will generate bytecode for |literal|.
    /// Additionally, if |eager_inner_literals| is not null, adds any eagerly
    /// compilable inner FunctionLiterals to this list.
    pub unsafe fn new_compilation_job(
        parse_info: Ptr<ParseInfo>,
        literal: Ptr<FunctionLiteral>,
        script: Handle_2<Script>,
        allocator: Ptr<AccountingAllocator>,
        eager_inner_literals: Ptr<vector<Ptr<FunctionLiteral>, allocator<Ptr<FunctionLiteral>>>>,
        local_isolate: Ptr<LocalIsolate>,
    ) -> unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>> {
        unique_ptr::<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_interpreter_compilation_job(
                parse_info,
                literal,
                script,
                allocator,
                eager_inner_literals,
                local_isolate,
            ))
            .0,
        ))
    }

    /// Creates a compilation job which will generate source positions for
    /// |literal| and when finalized, store the result into |existing_bytecode|.
    pub unsafe fn new_source_position_collection_job(
        parse_info: Ptr<ParseInfo>,
        literal: Ptr<FunctionLiteral>,
        existing_bytecode: Handle_2<BytecodeArray>,
        allocator: Ptr<AccountingAllocator>,
        local_isolate: Ptr<LocalIsolate>,
    ) -> unique_ptr<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>> {
        rt::scoped!(unique_ptr<InterpreterCompilationJob, default_delete<InterpreterCompilationJob>>, job = make_unique_interpreter_compilation_job(parse_info, literal, Handle_2::new(), allocator, Ptr::null(), local_isolate));
        job.compilation_info().set_bytecode_array(existing_bytecode);
        unique_ptr::<UnoptimizedCompilationJob, default_delete<UnoptimizedCompilationJob>>::from_unique_ptr(job.p())
    }

    pub unsafe fn for_each_bytecode(&self, f: Ptr<function_2>) {
        for operand_scale in rt::values_in(OPERAND_SCALES.p()) {
            for i in 0..Bytecodes::BYTECODE_COUNT {
                f.call(Bytecodes::from_byte(i as u8), operand_scale);
            }
        }
    }
}

pub static OPERAND_SCALES: rt::Const<[OperandScale; 3]> =
    rt::Const::new([operand_scale::SINGLE, operand_scale::DOUBLE, operand_scale::QUADRUPLE]);

impl Interpreter {
    pub unsafe fn initialize(&self) {
        let builtins = self.isolate.builtins();
        // Set the interpreter entry trampoline entry point now that builtins are
        // initialized.
        let code =
            <DirectHandle<Code>>::from_handle(self.isolate.builtins().code_handle(builtin::InterpreterEntryTrampoline));
        // DCHECK(builtins->is_initialized());
        // DCHECK(!code->has_instruction_stream());
        self.m().interpreter_entry_trampoline_instruction_start = code.instruction_start();
        // Initialize the dispatch table with pointers to IllegalHandler.
        // This way, if we ever run into a situation where an invalid/unknown opcode
        // is executed, this will be reported as a sandbox violation. This is
        // important as such crashes are typically the symptom of a bug that could
        // lead to arbitrary, attacker-controlled bytecode execution, which would
        // allow breaking out of the sandbox.
        let illegal_bytecode_handler = builtins.code(builtin::IllegalHandler);
        for i in 0..Self::DISPATCH_TABLE_SIZE {
            *self.dispatch_table.p().cast::<usize>().offset(i as isize).m() =
                illegal_bytecode_handler.instruction_start();
        }
        self.for_each_bytecode(Ptr::to(
            &mut rt::scoped::<function_2>(rt::function!(move |bytecode: Bytecode, operand_scale: OperandScale| {
                let builtin = builtin_index_from_bytecode(bytecode, operand_scale);
                let handler = builtins.code(builtin);
                Bytecodes::bytecode_has_handler(bytecode, operand_scale);
                self.set_bytecode_handler(bytecode, operand_scale, handler);
            }))
            .0,
        ));
        rt::dcheck!(self.is_dispatch_table_initialized());
    }

    pub unsafe fn is_dispatch_table_initialized(&self) -> bool { self.dispatch_table[0] != NULL_ADDRESS }
}
