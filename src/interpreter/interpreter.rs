// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter.cc, src/interpreter/interpreter.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{flush_i8_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_UnoptimizedCompilationJob;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_FunctionLiteral_ptr;
use crate::lib::string_view::basic_string_view;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::compiler::{CompilationJob, CompilationJob_Status, UnoptimizedCompilationJob};
use crate::src::codegen::source_position_table::SourcePositionTableBuilder;
use crate::src::codegen::unoptimized_compilation_info::UnoptimizedCompilationInfo;
use crate::src::common::globals::{kBitsPerByte, kMaxUInt8, kReleaseStore};
use crate::src::copies::lib::__functional::function::__Cr_function_fn_8ffb0;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_InterpreterCompilationJob_0;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::gen_::intl_wasm::bytecodes_builtins_list::{
    kIllegalBytecodeHandlerEncoding, kNumberOfBytecodeHandlers, kNumberOfWideBytecodeHandlers,
    kWideBytecodeToBuiltinsMapping,
};
use crate::src::handles::handles::{
    DirectHandle, Handle, handle_T_LocalIsolate_ptr_77, internal_handle_T_Isolate_ptr_72_3c72b, op_shl_135,
};
use crate::src::interpreter::bytecode_generator::BytecodeGenerator;
use crate::src::interpreter::bytecode_operands::{BytecodeOperands, ImplicitRegisterUse, OperandScale, operand_scale};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes, bytecode};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15;
use crate::src::objects::code::Code;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCompilationJob {
    pub base: UnoptimizedCompilationJob,
    pub zone_: Zone,
    pub compilation_info_: UnoptimizedCompilationInfo,
    pub local_isolate_: *mut LocalIsolate,
    pub generator_: BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCompilationJob_vtable {
    pub destroy: unsafe fn(*mut InterpreterCompilationJob),
    pub delete: unsafe fn(*mut InterpreterCompilationJob),
    pub ExecuteJobImpl: unsafe fn(*mut InterpreterCompilationJob) -> CompilationJob_Status,
    pub FinalizeJobImpl: unsafe fn(*mut InterpreterCompilationJob, usize, *mut Isolate) -> CompilationJob_Status,
    pub FinalizeJobImpl_2: unsafe fn(*mut InterpreterCompilationJob, usize, *mut LocalIsolate) -> CompilationJob_Status,
}

pub static InterpreterCompilationJob_VTABLE: rt::Const<(rt::VTable<InterpreterCompilationJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InterpreterCompilationJob_vtable {
            destroy: InterpreterCompilationJob::dtor,
            delete: |p0| unsafe {
                InterpreterCompilationJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ExecuteJobImpl: InterpreterCompilationJob::ExecuteJobImpl,
            FinalizeJobImpl: |p0, p1, p2| unsafe {
                InterpreterCompilationJob::FinalizeJobImpl(p0, rt::same_bytes(p1), p2)
            },
            FinalizeJobImpl_2: |p0, p1, p2| unsafe {
                InterpreterCompilationJob::FinalizeJobImpl_LocalIsolate_ptr(p0, rt::same_bytes(p1), p2)
            },
        },
    },));

impl InterpreterCompilationJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeGenerator::dtor(&raw mut (*this).generator_);
        Zone::dtor(&raw mut (*this).zone_);
        UnoptimizedCompilationJob::dtor(this as *mut UnoptimizedCompilationJob);
    }

    #[inline]
    pub unsafe fn generator(this: *mut Self) -> *mut BytecodeGenerator { &raw mut (*this).generator_ }
}

impl Interpreter {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).vptr = &raw const Interpreter_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).interpreter_entry_trampoline_instruction_start_ = kNullAddress;
        rt::memset_inline(
            &raw mut (*this).dispatch_table_ as *mut rt::c_void,
            0i32,
            size_of::<[usize; Self::kDispatchTableSize as usize]>(),
        );
    }
}

pub unsafe fn BuiltinIndexFromBytecode(bytecode: Bytecode, operand_scale: OperandScale) -> Builtin {
    let mut index = bytecode as i32;
    if operand_scale == operand_scale::kSingle {
        if Bytecodes::IsShortStar(bytecode) {
            index = bytecode::kFirstShortStar as i32;
        } else if bytecode > bytecode::kLastShortStar {
            // Adjust the index due to repeated handlers.
            index = index.wrapping_sub(Bytecodes::kShortStarCount - 1);
        }
    } else {
        // The table contains uint8_t offsets starting at 0 with
        // kIllegalBytecodeHandlerEncoding for illegal bytecode/scale combinations.
        let offset = *(kWideBytecodeToBuiltinsMapping.p() as *const u8).offset(index as isize);
        if offset == kIllegalBytecodeHandlerEncoding {
            return builtin::IllegalHandler;
        } else {
            index = kNumberOfBytecodeHandlers.wrapping_add(offset as i32);
            if operand_scale == operand_scale::kQuadruple {
                index = index.wrapping_add(kNumberOfWideBytecodeHandlers);
            }
        }
    }
    Builtins::FromInt(builtin::FirstBytecodeHandler.wrapping_add(index))
}

impl Interpreter {
    pub unsafe fn GetBytecodeHandler(
        this: *mut Self,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
        let builtin = BuiltinIndexFromBytecode(bytecode, operand_scale);
        Builtins::code(Isolate::builtins((*this).isolate_), builtin)
    }

    /// Set the bytecode handler for |bytecode| and |operand_scale|.
    pub unsafe fn SetBytecodeHandler(
        this: *mut Self,
        bytecode: Bytecode,
        operand_scale: OperandScale,
        handler: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    ) {
        let index = Self::GetDispatchTableIndex(bytecode, operand_scale);
        *(&raw mut (*this).dispatch_table_ as *mut usize).add(index) = Code::instruction_start(handler.op_arrow());
    }

    /// Get dispatch table index of bytecode.
    pub unsafe fn GetDispatchTableIndex(bytecode: Bytecode, operand_scale: OperandScale) -> usize {
        let index = bytecode as usize;
        index.wrapping_add(
            (BytecodeOperands::OperandScaleAsIndex(operand_scale) as usize)
                .wrapping_mul(Interpreter_GetDispatchTableIndex_kEntriesPerOperandScale),
        )
    }
}

pub const Interpreter_GetDispatchTableIndex_kEntriesPerOperandScale: usize = (1u32 << kBitsPerByte) as usize;

pub unsafe fn MaybePrintAst(parse_info: *mut ParseInfo, compilation_info: *mut UnoptimizedCompilationInfo) {
    if !FlagValues::print_ast.to_bool() {
        return;
    }
    rt::local!(os, StdoutStream);
    StdoutStream::ctor(os);
    let _os = rt::guard(os);
    let mut name = FunctionLiteral::GetDebugName(UnoptimizedCompilationInfo::literal(compilation_info));
    let _name = rt::guard(&raw mut name);
    ostream::__Cr_op_shl_fn_54236(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"[generating bytecode for function: ".as_ptr()),
                name.get(),
            ),
            c"]".as_ptr(),
        ),
        Some(endl_i8_char_traits_i8),
    );
}

pub unsafe fn ShouldPrintBytecode(shared: DirectHandle<SharedFunctionInfo>) -> bool {
    if !(*v8_flags.p()).print_bytecode.to_bool() {
        return false;
    }
    // Checks whether function passed the filter.
    if SharedFunctionInfo::is_toplevel(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        let filter = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
            (*v8_flags.p()).print_bytecode_filter.to_i8_ptr(),
        );
        filter.empty() || (filter.length() == 1 && *filter.op_index(0) as u8 == b'*')
    } else {
        SharedFunctionInfo::PassesFilter(
            shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            (*v8_flags.p()).print_bytecode_filter.to_i8_ptr(),
        )
    }
}

impl InterpreterCompilationJob {
    pub unsafe fn ctor(
        this: *mut Self,
        parse_info: *mut ParseInfo,
        literal: *mut FunctionLiteral,
        script: Handle<Script>,
        allocator: *mut AccountingAllocator,
        eager_inner_literals: *mut vector_FunctionLiteral_ptr,
        local_isolate: *mut LocalIsolate,
    ) {
        (*this).base.base.vptr = &raw const InterpreterCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        *(this as *mut UnoptimizedCompilationJob) = UnoptimizedCompilationJob::new(
            ParseInfo::stack_limit(parse_info),
            parse_info,
            &raw mut (*this).compilation_info_,
        );
        (*this).base.base.vptr = &raw const InterpreterCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        Zone::ctor(&raw mut (*this).zone_, allocator, c"InterpreterCompilationJob".as_ptr());
        UnoptimizedCompilationInfo::ctor(
            &raw mut (*this).compilation_info_,
            &raw mut (*this).zone_,
            parse_info,
            literal,
        );
        (*this).local_isolate_ = local_isolate;
        BytecodeGenerator::ctor(
            &raw mut (*this).generator_,
            local_isolate,
            &raw mut (*this).zone_,
            &raw mut (*this).compilation_info_,
            ParseInfo::ast_string_constants(parse_info),
            eager_inner_literals,
            script,
        );
    }

    pub unsafe fn ExecuteJobImpl(this: *mut Self) -> CompilationJob_Status {
        // TODO(lpy): add support for background compilation RCS trace.
        // Print AST if flag is enabled. Note, if compiling on a background thread
        // then ASTs from different functions may be intersperse when printed.
        MaybePrintAst(
            UnoptimizedCompilationJob::parse_info(this as *const UnoptimizedCompilationJob),
            UnoptimizedCompilationJob::compilation_info(this as *const UnoptimizedCompilationJob),
        );
        LocalIsolate::internal_ParkIfOnBackgroundAndExecute_Lambda_Lambda_58_3db7b(
            (*this).local_isolate_,
            InterpreterCompilationJob_ExecuteJobImpl_Lambda { this_: this },
        );
        if BytecodeGenerator::HasStackOverflow(Self::generator(this)) {
            return CompilationJob::FAILED;
        }
        CompilationJob::SUCCEEDED
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCompilationJob_ExecuteJobImpl_Lambda {
    pub this_: *mut InterpreterCompilationJob,
}

impl InterpreterCompilationJob_ExecuteJobImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::GenerateBytecode(
            InterpreterCompilationJob::generator((*this).this_),
            UnoptimizedCompilationJob::stack_limit((*this).this_ as *const UnoptimizedCompilationJob),
        );
    }
}

impl InterpreterCompilationJob {
    pub unsafe fn FinalizeJobImpl(
        this: *mut Self,
        shared_info: DirectHandle<SharedFunctionInfo>,
        isolate: *mut Isolate,
    ) -> CompilationJob_Status {
        Self::DoFinalizeJobImpl_Isolate(this, shared_info, isolate)
    }

    pub unsafe fn FinalizeJobImpl_LocalIsolate_ptr(
        this: *mut Self,
        shared_info: DirectHandle<SharedFunctionInfo>,
        isolate: *mut LocalIsolate,
    ) -> CompilationJob_Status {
        Self::DoFinalizeJobImpl_LocalIsolate(this, shared_info, isolate)
    }

    pub unsafe fn DoFinalizeJobImpl_Isolate(
        this: *mut Self,
        shared_info: DirectHandle<SharedFunctionInfo>,
        isolate: *mut Isolate,
    ) -> CompilationJob_Status {
        let mut bytecodes = UnoptimizedCompilationInfo::bytecode_array(&raw const (*this).compilation_info_);
        if bytecodes.base.is_null() {
            bytecodes = BytecodeGenerator::FinalizeBytecode_Isolate(
                Self::generator(this),
                isolate,
                internal_handle_T_Isolate_ptr_72_3c72b::<Script>(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                        SharedFunctionInfo::script(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
            );
            if BytecodeGenerator::HasStackOverflow(Self::generator(this)) {
                return CompilationJob::FAILED;
            }
            UnoptimizedCompilationInfo::SetBytecodeArray(
                UnoptimizedCompilationJob::compilation_info(this as *const UnoptimizedCompilationJob),
                bytecodes,
            );
        }
        if UnoptimizedCompilationInfo::SourcePositionRecordingMode(UnoptimizedCompilationJob::compilation_info(
            this as *const UnoptimizedCompilationJob,
        )) == SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS
        {
            let source_position_table =
                BytecodeGenerator::FinalizeSourcePositionTable_Isolate(Self::generator(this), isolate);
            BytecodeArray::set_source_position_table(
                bytecodes.internal_op_arrow_const_e867b().op_arrow(),
                source_position_table.internal_op_deref_const_6bcd5(),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        if ShouldPrintBytecode(shared_info) {
            rt::local!(os, StdoutStream);
            StdoutStream::ctor(os);
            let _os = rt::guard(os);
            let mut name = FunctionLiteral::GetDebugName(UnoptimizedCompilationInfo::literal(
                UnoptimizedCompilationJob::compilation_info(this as *const UnoptimizedCompilationJob),
            ));
            let _name = rt::guard(&raw mut name);
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_135::<SharedFunctionInfo>(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    os as *mut ostream,
                                    c"[generated bytecode for function: ".as_ptr(),
                                ),
                                name.get(),
                            ),
                            c" (".as_ptr(),
                        ),
                        shared_info,
                    ),
                    c")]".as_ptr(),
                ),
                Some(endl_i8_char_traits_i8),
            );
            ostream::__Cr_op_shl_fn_54236(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"Bytecode length: ".as_ptr()),
                    BytecodeArray::length(bytecodes.internal_op_arrow_const_e867b().op_arrow()),
                ),
                Some(endl_i8_char_traits_i8),
            );
            BytecodeArray::Disassemble(bytecodes.internal_op_arrow_const_e867b().op_arrow(), os as *mut ostream);
            ostream::__Cr_op_shl_fn_54236(os as *mut ostream, Some(flush_i8_char_traits_i8));
        }
        CompilationJob::SUCCEEDED
    }

    pub unsafe fn DoFinalizeJobImpl_LocalIsolate(
        this: *mut Self,
        shared_info: DirectHandle<SharedFunctionInfo>,
        isolate: *mut LocalIsolate,
    ) -> CompilationJob_Status {
        let mut bytecodes = UnoptimizedCompilationInfo::bytecode_array(&raw const (*this).compilation_info_);
        if bytecodes.base.is_null() {
            bytecodes = BytecodeGenerator::FinalizeBytecode_LocalIsolate(
                Self::generator(this),
                isolate,
                handle_T_LocalIsolate_ptr_77::<Script>(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                        SharedFunctionInfo::script(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
            );
            if BytecodeGenerator::HasStackOverflow(Self::generator(this)) {
                return CompilationJob::FAILED;
            }
            UnoptimizedCompilationInfo::SetBytecodeArray(
                UnoptimizedCompilationJob::compilation_info(this as *const UnoptimizedCompilationJob),
                bytecodes,
            );
        }
        if UnoptimizedCompilationInfo::SourcePositionRecordingMode(UnoptimizedCompilationJob::compilation_info(
            this as *const UnoptimizedCompilationJob,
        )) == SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS
        {
            let source_position_table =
                BytecodeGenerator::FinalizeSourcePositionTable_LocalIsolate(Self::generator(this), isolate);
            BytecodeArray::set_source_position_table(
                bytecodes.internal_op_arrow_const_e867b().op_arrow(),
                source_position_table.internal_op_deref_const_6bcd5(),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        if ShouldPrintBytecode(shared_info) {
            rt::local!(os, StdoutStream);
            StdoutStream::ctor(os);
            let _os = rt::guard(os);
            let mut name = FunctionLiteral::GetDebugName(UnoptimizedCompilationInfo::literal(
                UnoptimizedCompilationJob::compilation_info(this as *const UnoptimizedCompilationJob),
            ));
            let _name = rt::guard(&raw mut name);
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_135::<SharedFunctionInfo>(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    os as *mut ostream,
                                    c"[generated bytecode for function: ".as_ptr(),
                                ),
                                name.get(),
                            ),
                            c" (".as_ptr(),
                        ),
                        shared_info,
                    ),
                    c")]".as_ptr(),
                ),
                Some(endl_i8_char_traits_i8),
            );
            ostream::__Cr_op_shl_fn_54236(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"Bytecode length: ".as_ptr()),
                    BytecodeArray::length(bytecodes.internal_op_arrow_const_e867b().op_arrow()),
                ),
                Some(endl_i8_char_traits_i8),
            );
            BytecodeArray::Disassemble(bytecodes.internal_op_arrow_const_e867b().op_arrow(), os as *mut ostream);
            ostream::__Cr_op_shl_fn_54236(os as *mut ostream, Some(flush_i8_char_traits_i8));
        }
        CompilationJob::SUCCEEDED
    }
}

impl Interpreter {
    /// Creates a compilation job which will generate bytecode for |literal|.
    /// Additionally, if |eager_inner_literals| is not null, adds any eagerly
    /// compilable inner FunctionLiterals to this list.
    pub unsafe fn NewCompilationJob(
        parse_info: *mut ParseInfo,
        literal: *mut FunctionLiteral,
        script: Handle<Script>,
        allocator: *mut AccountingAllocator,
        eager_inner_literals: *mut vector_FunctionLiteral_ptr,
        local_isolate: *mut LocalIsolate,
    ) -> unique_ptr_UnoptimizedCompilationJob {
        unique_ptr_UnoptimizedCompilationJob::__Cr_new_T_192_5224d::<InterpreterCompilationJob>(
            &mut rt::scoped(make_unique_InterpreterCompilationJob_0(
                parse_info,
                literal,
                script,
                allocator,
                eager_inner_literals,
                local_isolate,
            ))
            .0,
        )
    }

    /// Creates a compilation job which will generate source positions for
    /// |literal| and when finalized, store the result into |existing_bytecode|.
    pub unsafe fn NewSourcePositionCollectionJob(
        parse_info: *mut ParseInfo,
        literal: *mut FunctionLiteral,
        existing_bytecode: Handle<BytecodeArray>,
        allocator: *mut AccountingAllocator,
        local_isolate: *mut LocalIsolate,
    ) -> unique_ptr_UnoptimizedCompilationJob {
        let mut job = make_unique_InterpreterCompilationJob_0(
            parse_info,
            literal,
            Handle::<Script>::new(),
            allocator,
            std::ptr::null_mut::<vector_FunctionLiteral_ptr>(),
            local_isolate,
        );
        let _job = rt::guard(&raw mut job);
        UnoptimizedCompilationInfo::SetBytecodeArray(
            UnoptimizedCompilationJob::compilation_info(job.op_arrow() as *const UnoptimizedCompilationJob),
            existing_bytecode,
        );
        unique_ptr_UnoptimizedCompilationJob::__Cr_new_T_192_5224d::<InterpreterCompilationJob>(&raw mut job)
    }

    pub unsafe fn ForEachBytecode(this: *mut Self, f: *const __Cr_function_fn_8ffb0) {
        for operand_scale in rt::values_in(Interpreter_ForEachBytecode_kOperandScales.p()) {
            for i in 0..Bytecodes::kBytecodeCount {
                __Cr_function_fn_8ffb0::call(f, Bytecodes::FromByte(i as u8), operand_scale);
            }
        }
    }
}

pub static Interpreter_ForEachBytecode_kOperandScales: rt::Const<[OperandScale; 3]> =
    rt::Const::new([operand_scale::kSingle, operand_scale::kDouble, operand_scale::kQuadruple]);

impl Interpreter {
    pub unsafe fn Initialize(this: *mut Self) {
        let builtins = Isolate::builtins((*this).isolate_);
        // Set the interpreter entry trampoline entry point now that builtins are
        // initialized.
        let code = DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
            Isolate::builtins((*this).isolate_),
            builtin::InterpreterEntryTrampoline,
        ));
        (*this).interpreter_entry_trampoline_instruction_start_ =
            Code::instruction_start(code.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        // Initialize the dispatch table with pointers to IllegalHandler.
        // This way, if we ever run into a situation where an invalid/unknown opcode
        // is executed, this will be reported as a sandbox violation. This is
        // important as such crashes are typically the symptom of a bug that could
        // lead to arbitrary, attacker-controlled bytecode execution, which would
        // allow breaking out of the sandbox.
        let illegal_bytecode_handler = Builtins::code(builtins, builtin::IllegalHandler);
        for i in 0..Self::kDispatchTableSize {
            *(&raw mut (*this).dispatch_table_ as *mut usize).offset(i as isize) =
                Code::instruction_start(illegal_bytecode_handler.op_arrow());
        }
        {
            rt::temp!(t_1, __Cr_function_fn_8ffb0);
            __Cr_function_fn_8ffb0::ctor_Lambda_void(t_1.p(), Interpreter_Initialize_Lambda { this_: this, builtins });
            Self::ForEachBytecode(this, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Interpreter_Initialize_Lambda {
    pub this_: *mut Interpreter,
    pub builtins: *mut Builtins,
}

impl Interpreter_Initialize_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, bytecode: Bytecode, operand_scale: OperandScale) {
        let builtin = BuiltinIndexFromBytecode(bytecode, operand_scale);
        let handler = Builtins::code((*this).builtins, builtin);
        Bytecodes::BytecodeHasHandler(bytecode, operand_scale);
        Interpreter::SetBytecodeHandler((*this).this_, bytecode, operand_scale, handler);
    }
}

impl Interpreter {
    pub unsafe fn IsDispatchTableInitialized(this: *const Self) -> bool { (*this).dispatch_table_[0] != kNullAddress }
}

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
pub struct Interpreter_vtable {
    pub destroy: unsafe fn(*mut Interpreter),
    pub delete: unsafe fn(*mut Interpreter),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Interpreter {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub dispatch_table_: [usize; Interpreter::kDispatchTableSize as usize],
    pub interpreter_entry_trampoline_instruction_start_: usize,
}

pub static Interpreter_VTABLE: rt::Const<(rt::VTable<Interpreter_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Interpreter_vtable {
        destroy: Interpreter::dtor,
        delete: |p0| unsafe {
            Interpreter::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl Interpreter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn dispatch_table_address(this: *mut Self) -> usize { &raw mut (*this).dispatch_table_[0] as usize }

    #[inline]
    pub unsafe fn address_of_interpreter_entry_trampoline_instruction_start(this: *const Self) -> usize {
        &raw const (*this).interpreter_entry_trampoline_instruction_start_ as usize
    }

    pub const kNumberOfWideVariants: i32 = BytecodeOperands::kOperandScaleCount;

    pub const kDispatchTableSize: i32 = Self::kNumberOfWideVariants * (kMaxUInt8 + 1);
}
