// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter.cc, src/interpreter/interpreter.h

use crate::builtin_definitions::builtin;
use crate::experimental::redline::fast::scope::Call;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::memory::{UniquePtrI8Array, UniquePtrInterpreterCompilationJob, UniquePtrUnoptimizedCompilationJob};
use crate::lib::ostream::{basic_ostream, flush, print_str};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorFunctionLiteral;
use crate::src::ast::ast::{
    ArrayLiteralBoilerplateBuilder, BuildBoilerplateDescription, FunctionLiteral, GetOrBuildDescription,
    GetTemplateObject,
};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::compiler::{CompilationJobStatus, Compiler, GetSharedFunctionInfo, UnoptimizedCompilationJob};
use crate::src::codegen::source_position_table::RecordingMode;
use crate::src::codegen::unoptimized_compilation_info::UnoptimizedCompilationInfo;
use crate::src::common::globals::{AllocationType, BITS_PER_BYTE, MAX_UINT8, RELEASE_STORE};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::Call_2;
use crate::src::copies::lib::functional::function_2;
use crate::src::copies::lib::memory::make_unique_interpreter_compilation_job;
use crate::src::copies::lib::ostream::endl;
use crate::src::execution::isolate;
use crate::src::execution::isolate::{BigintProcessor, ForSandbox, Isolate, RootsTable};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::gen_::intl_wasm::bytecodes_builtins_list::{
    ILLEGAL_BYTECODE_HANDLER_ENCODING, NUMBER_OF_BYTECODE_HANDLERS, NUMBER_OF_WIDE_BYTECODE_HANDLERS,
    WIDE_BYTECODE_TO_BUILTINS_MAPPING,
};
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_2, DirectHandle_3, Handle, Handle_2, Handle_3, IndirectHandle, New_3,
    print_property_cell,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory_base;
use crate::src::heap::factory::{AllocateRaw, AllocationTypeForInPlaceInternalizableString, Factory};
use crate::src::heap::factory_base::{
    AllocateRawWithImmortalMap, EmptyFixedArray, EmptyString, FactoryBase, IteratorSymbol, NanValue, NewFixedArray,
    NewHeapNumber, NewNumber, NewRawStringWithMap, NewTrustedByteArray, NewTrustedFixedArray, NullValue, ReadOnlyRoots,
    TheHoleValue, ToBoolean, UndefinedValue, UninitializedValue,
};
use crate::src::heap::local_factory::LocalFactory;
use crate::src::interpreter::bytecode_generator::{BytecodeGenerator, FinalizeSourcePositionTable};
use crate::src::interpreter::bytecode_operands::{BytecodeOperands, ImplicitRegisterUse, OperandScale, operand_scale};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::numbers::conversions::{Construct, StringToBigIntHelper};
use crate::src::objects::bigint::{FreshlyAllocatedBigInt, MutableBigInt, Terminate, ThrowBigintTooBig};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::debug_objects::CoverageInfo;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::literal_objects::{ClassBoilerplate, Make, Make_2, ObjectBoilerplateDescription};
use crate::src::objects::name::Name;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedSmi};
use crate::src::objects::templates::{FunctionTemplateInfo, GetOrCreateSharedFunctionInfo};
use crate::src::objects::trusted_object::{ExposedTrustedObject, InitDontPublish};
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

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
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub dispatch_table: [usize; Interpreter::DISPATCH_TABLE_SIZE as usize],
    pub interpreter_entry_trampoline_instruction_start: usize,
}

impl Interpreter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn dispatch_table_address(this: *mut Self) -> usize { &raw mut (*this).dispatch_table[0] as usize }

    #[inline]
    pub unsafe fn address_of_interpreter_entry_trampoline_instruction_start(this: *const Self) -> usize {
        &raw const (*this).interpreter_entry_trampoline_instruction_start as usize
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
    type_info: std::ptr::null(),
    slots: InterpreterVtable {
        destroy: Interpreter::destroy,
        delete: |p0| unsafe {
            Interpreter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCompilationJob {
    pub base: UnoptimizedCompilationJob,
    pub zone: Zone,
    pub compilation_info: UnoptimizedCompilationInfo,
    pub local_isolate: *mut LocalIsolate,
    pub generator: BytecodeGenerator,
}

impl InterpreterCompilationJob {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeGenerator::destroy(&raw mut (*this).generator);
        Zone::destroy(&raw mut (*this).zone);
        UnoptimizedCompilationJob::destroy(this as *mut UnoptimizedCompilationJob);
    }

    #[inline]
    pub unsafe fn generator(this: *mut Self) -> *mut BytecodeGenerator { &raw mut (*this).generator }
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
        type_info: std::ptr::null(),
        slots: InterpreterCompilationJobVtable {
            destroy: InterpreterCompilationJob::destroy,
            delete: |p0| unsafe {
                InterpreterCompilationJob::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            execute_job_impl: |p0| unsafe { InterpreterCompilationJob::execute_job_impl(p0) as u32 },
            finalize_job_impl: |p0, p1, p2| unsafe {
                InterpreterCompilationJob::finalize_job_impl(p0, rt::same_bytes(p1), p2) as u32
            },
            finalize_job_impl_2: |p0, p1, p2| unsafe {
                InterpreterCompilationJob::finalize_job_impl_local_isolate(p0, rt::same_bytes(p1), p2) as u32
            },
        },
    },));

impl Interpreter {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).vptr = &raw const INTERPRETER_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).interpreter_entry_trampoline_instruction_start = NULL_ADDRESS;
        rt::memset_inline(
            &raw mut (*this).dispatch_table as *mut rt::c_void,
            0i32,
            size_of::<[usize; Self::DISPATCH_TABLE_SIZE as usize]>(),
        );
    }
}

pub unsafe fn builtin_index_from_bytecode(bytecode: Bytecode, operand_scale: OperandScale) -> Builtin {
    let mut index = bytecode as i32;
    if operand_scale == operand_scale::SINGLE {
        if Bytecodes::is_short_star(bytecode) {
            index = Bytecode::FirstShortStar as i32;
        } else if bytecode as u8 > Bytecode::LastShortStar as u8 {
            // Adjust the index due to repeated handlers.
            index = index.wrapping_sub(Bytecodes::SHORT_STAR_COUNT - 1);
        }
    } else {
        // The table contains uint8_t offsets starting at 0 with
        // ILLEGAL_BYTECODE_HANDLER_ENCODING for illegal bytecode/scale combinations.
        let offset = *(WIDE_BYTECODE_TO_BUILTINS_MAPPING.p() as *const u8).offset(index as isize);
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
    pub unsafe fn get_bytecode_handler(
        this: *mut Self,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) -> Tagged<Code> {
        let builtin = builtin_index_from_bytecode(bytecode, operand_scale);
        Builtins::code(Isolate::builtins((*this).isolate), builtin)
    }

    /// Set the bytecode handler for |bytecode| and |operand_scale|.
    pub unsafe fn set_bytecode_handler(
        this: *mut Self,
        bytecode: Bytecode,
        operand_scale: OperandScale,
        handler: Tagged<Code>,
    ) {
        let index = Self::get_dispatch_table_index(bytecode, operand_scale);
        *(&raw mut (*this).dispatch_table as *mut usize).add(index) = Code::instruction_start(handler.arrow());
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

pub unsafe fn maybe_print_ast(parse_info: *mut ParseInfo, compilation_info: *mut UnoptimizedCompilationInfo) {
    if !FlagValues::PRINT_AST.to_bool() {
        return;
    }
    rt::object!(os = StdoutStream::construct());
    rt::scoped!(
        UniquePtrI8Array,
        name = FunctionLiteral::get_debug_name(UnoptimizedCompilationInfo::literal(compilation_info))
    );
    basic_ostream::shl(
        print_str(
            print_str(print_str(os as *mut basic_ostream, c"[generating bytecode for function: ".as_ptr()), name.get()),
            c"]".as_ptr(),
        ),
        Some(endl),
    );
}

pub unsafe fn should_print_bytecode(shared: DirectHandle<SharedFunctionInfo>) -> bool {
    if !(*V8_FLAGS.p()).print_bytecode.to_bool() {
        return false;
    }
    // Checks whether function passed the filter.
    if SharedFunctionInfo::is_toplevel(shared.arrow().arrow().arrow()) {
        let filter = basic_string_view::<i8, CharTraitsI8>::from_s((*V8_FLAGS.p()).print_bytecode_filter.to_str());
        filter.empty() || (filter.length() == 1 && *filter.index(0) as u8 == b'*')
    } else {
        SharedFunctionInfo::passes_filter(
            shared.arrow().arrow().arrow(),
            (*V8_FLAGS.p()).print_bytecode_filter.to_str(),
        )
    }
}

impl InterpreterCompilationJob {
    pub unsafe fn construct(
        this: *mut Self,
        parse_info: *mut ParseInfo,
        literal: *mut FunctionLiteral,
        script: Handle<Script>,
        allocator: *mut AccountingAllocator,
        eager_inner_literals: *mut VectorFunctionLiteral,
        local_isolate: *mut LocalIsolate,
    ) {
        (*this).base.base.vptr = &raw const INTERPRETER_COMPILATION_JOB_VTABLE.0.0.slots as *const rt::Table;
        *(this as *mut UnoptimizedCompilationJob) = UnoptimizedCompilationJob::new(
            ParseInfo::stack_limit(parse_info),
            parse_info,
            &raw mut (*this).compilation_info,
        );
        (*this).base.base.vptr = &raw const INTERPRETER_COMPILATION_JOB_VTABLE.0.0.slots as *const rt::Table;
        Zone::construct(&raw mut (*this).zone, allocator, c"InterpreterCompilationJob".as_ptr());
        UnoptimizedCompilationInfo::construct(
            &raw mut (*this).compilation_info,
            &raw mut (*this).zone,
            parse_info,
            literal,
        );
        (*this).local_isolate = local_isolate;
        BytecodeGenerator::construct(
            &raw mut (*this).generator,
            local_isolate,
            &raw mut (*this).zone,
            &raw mut (*this).compilation_info,
            ParseInfo::ast_string_constants(parse_info),
            eager_inner_literals,
            script,
        );
    }

    pub unsafe fn execute_job_impl(this: *mut Self) -> CompilationJobStatus {
        // TODO(lpy): add support for background compilation RCS trace.
        // Print AST if flag is enabled. Note, if compiling on a background thread
        // then ASTs from different functions may be intersperse when printed.
        maybe_print_ast(
            UnoptimizedCompilationJob::parse_info(this as *const UnoptimizedCompilationJob),
            UnoptimizedCompilationJob::compilation_info(this as *const UnoptimizedCompilationJob),
        );
        LocalIsolate::park_if_on_background_and_execute::<InterpreterCompilationJobExecuteJobImplClosure>(
            (*this).local_isolate,
            InterpreterCompilationJobExecuteJobImplClosure { this_: this },
        );
        if BytecodeGenerator::has_stack_overflow(Self::generator(this)) {
            return CompilationJobStatus::FAILED;
        }
        CompilationJobStatus::SUCCEEDED
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCompilationJobExecuteJobImplClosure {
    pub this_: *mut InterpreterCompilationJob,
}

impl InterpreterCompilationJobExecuteJobImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::generate_bytecode(
            InterpreterCompilationJob::generator((*this).this_),
            UnoptimizedCompilationJob::stack_limit((*this).this_ as *const UnoptimizedCompilationJob),
        );
    }
}

impl Call_2 for InterpreterCompilationJobExecuteJobImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { InterpreterCompilationJobExecuteJobImplClosure::call(this) }
}

impl InterpreterCompilationJob {
    pub unsafe fn finalize_job_impl(
        this: *mut Self,
        shared_info: DirectHandle<SharedFunctionInfo>,
        isolate: *mut Isolate,
    ) -> CompilationJobStatus {
        Self::do_finalize_job_impl::<Isolate, Factory, MaybeDirectHandle<Name>>(this, shared_info, isolate)
    }

    pub unsafe fn finalize_job_impl_local_isolate(
        this: *mut Self,
        shared_info: DirectHandle<SharedFunctionInfo>,
        isolate: *mut LocalIsolate,
    ) -> CompilationJobStatus {
        Self::do_finalize_job_impl::<LocalIsolate, LocalFactory, DirectHandle<Name>>(this, shared_info, isolate)
    }

    pub unsafe fn do_finalize_job_impl<IsolateT: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        shared_info: DirectHandle<SharedFunctionInfo>,
        isolate: *mut IsolateT,
    ) -> CompilationJobStatus
    where
        StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
        FactoryBase<T>: NewFixedArray
            + factory_base::Isolate<IsolateT>
            + NewHeapNumber<{ AllocationType::Old as u8 }>
            + NewNumber
            + EmptyString
            + ReadOnlyRoots
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>
            + ToBoolean
            + NullValue
            + UndefinedValue
            + TheHoleValue
            + AllocateRawWithImmortalMap
            + UninitializedValue
            + NewTrustedByteArray
            + NewTrustedFixedArray
            + EmptyFixedArray
            + IteratorSymbol
            + NanValue,
        IsolateT: isolate::Factory<T> + BigintProcessor + RootsTable + ForSandbox,
        Compiler: GetSharedFunctionInfo<IsolateT>,
        DirectHandle<SharedFunctionInfo>: IndirectHandle<IsolateT, SharedFunctionInfo>,
        FunctionTemplateInfo: GetOrCreateSharedFunctionInfo<IsolateT, U>,
        U: New_3,
        ObjectBoilerplateDescription: Make<IsolateT>,
        ArrayLiteralBoilerplateBuilder: BuildBoilerplateDescription<IsolateT>,
        TaggedSmi: Handle_2<IsolateT, Smi> + DirectHandle_2<IsolateT, Smi>,
        T: AllocationTypeForInPlaceInternalizableString + AllocateRaw,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: Handle_2<IsolateT, FreshlyAllocatedBigInt>,
        ClassBoilerplate: Make_2<IsolateT>,
        GetTemplateObject: GetOrBuildDescription<IsolateT>,
        *const CoverageInfo: Handle_3<IsolateT, CoverageInfo>,
        *const BytecodeWrapper: DirectHandle_3<IsolateT, BytecodeWrapper>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
        Tagged<BytecodeArray>: Handle_2<IsolateT, BytecodeArray>,
        Tagged<Script>: Handle_2<IsolateT, Script>,
        BytecodeGenerator: FinalizeSourcePositionTable<IsolateT>,
    {
        let mut bytecodes = UnoptimizedCompilationInfo::bytecode_array(&raw const (*this).compilation_info);
        if bytecodes.base.is_null() {
            bytecodes = BytecodeGenerator::finalize_bytecode::<IsolateT, T, U>(
                Self::generator(this),
                isolate,
                <Tagged<Script> as Handle_2<IsolateT, Script>>::handle(
                    cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                        shared_info.arrow().arrow().arrow(),
                    )),
                    isolate,
                ),
            );
            if BytecodeGenerator::has_stack_overflow(Self::generator(this)) {
                return CompilationJobStatus::FAILED;
            }
            UnoptimizedCompilationInfo::set_bytecode_array(
                UnoptimizedCompilationJob::compilation_info(this as *const UnoptimizedCompilationJob),
                bytecodes,
            );
        }
        if matches!(
            UnoptimizedCompilationInfo::source_position_recording_mode(UnoptimizedCompilationJob::compilation_info(
                this as *const UnoptimizedCompilationJob
            )),
            RecordingMode::RECORD_SOURCE_POSITIONS
        ) {
            let source_position_table =
                <BytecodeGenerator as FinalizeSourcePositionTable<IsolateT>>::finalize_source_position_table(
                    Self::generator(this),
                    isolate,
                );
            BytecodeArray::set_source_position_table(
                bytecodes.arrow().arrow(),
                source_position_table.deref(),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if should_print_bytecode(shared_info) {
            rt::object!(os = StdoutStream::construct());
            rt::scoped!(
                UniquePtrI8Array,
                name = FunctionLiteral::get_debug_name(UnoptimizedCompilationInfo::literal(
                    UnoptimizedCompilationJob::compilation_info(this as *const UnoptimizedCompilationJob)
                ))
            );
            basic_ostream::shl(
                print_str(
                    print_property_cell::<SharedFunctionInfo>(
                        print_str(
                            print_str(
                                print_str(os as *mut basic_ostream, c"[generated bytecode for function: ".as_ptr()),
                                name.get(),
                            ),
                            c" (".as_ptr(),
                        ),
                        shared_info,
                    ),
                    c")]".as_ptr(),
                ),
                Some(endl),
            );
            basic_ostream::shl(
                basic_ostream::shl_i32(
                    print_str(os as *mut basic_ostream, c"Bytecode length: ".as_ptr()),
                    BytecodeArray::length(bytecodes.arrow().arrow()),
                ),
                Some(endl),
            );
            BytecodeArray::disassemble(bytecodes.arrow().arrow(), os as *mut basic_ostream);
            basic_ostream::shl(os as *mut basic_ostream, Some(flush));
        }
        CompilationJobStatus::SUCCEEDED
    }
}

impl Interpreter {
    /// Creates a compilation job which will generate bytecode for |literal|.
    /// Additionally, if |eager_inner_literals| is not null, adds any eagerly
    /// compilable inner FunctionLiterals to this list.
    pub unsafe fn new_compilation_job(
        parse_info: *mut ParseInfo,
        literal: *mut FunctionLiteral,
        script: Handle<Script>,
        allocator: *mut AccountingAllocator,
        eager_inner_literals: *mut VectorFunctionLiteral,
        local_isolate: *mut LocalIsolate,
    ) -> UniquePtrUnoptimizedCompilationJob {
        UniquePtrUnoptimizedCompilationJob::from_unique_ptr::<
            UniquePtrInterpreterCompilationJob,
            InterpreterCompilationJob,
        >(
            &mut rt::scoped(make_unique_interpreter_compilation_job(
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
    pub unsafe fn new_source_position_collection_job(
        parse_info: *mut ParseInfo,
        literal: *mut FunctionLiteral,
        existing_bytecode: Handle<BytecodeArray>,
        allocator: *mut AccountingAllocator,
        local_isolate: *mut LocalIsolate,
    ) -> UniquePtrUnoptimizedCompilationJob {
        rt::scoped!(
            UniquePtrInterpreterCompilationJob,
            job = make_unique_interpreter_compilation_job(
                parse_info,
                literal,
                Handle::<Script>::new(),
                allocator,
                std::ptr::null_mut::<VectorFunctionLiteral>(),
                local_isolate
            )
        );
        UnoptimizedCompilationInfo::set_bytecode_array(
            UnoptimizedCompilationJob::compilation_info(job.arrow() as *const UnoptimizedCompilationJob),
            existing_bytecode,
        );
        UniquePtrUnoptimizedCompilationJob::from_unique_ptr::<
            UniquePtrInterpreterCompilationJob,
            InterpreterCompilationJob,
        >(&raw mut job)
    }

    pub unsafe fn for_each_bytecode(this: *mut Self, f: *const function_2) {
        for operand_scale in rt::values_in(OPERAND_SCALES.p()) {
            for i in 0..Bytecodes::BYTECODE_COUNT {
                function_2::call(f, Bytecodes::from_byte(i as u8), operand_scale);
            }
        }
    }
}

pub static OPERAND_SCALES: rt::Const<[OperandScale; 3]> =
    rt::Const::new([operand_scale::SINGLE, operand_scale::DOUBLE, operand_scale::QUADRUPLE]);

impl Interpreter {
    pub unsafe fn initialize(this: *mut Self) {
        let builtins = Isolate::builtins((*this).isolate);
        // Set the interpreter entry trampoline entry point now that builtins are
        // initialized.
        let code = DirectHandle::<Code>::from_handle(Builtins::code_handle(
            Isolate::builtins((*this).isolate),
            builtin::InterpreterEntryTrampoline,
        ));
        (*this).interpreter_entry_trampoline_instruction_start = Code::instruction_start(code.arrow().arrow().arrow());
        // Initialize the dispatch table with pointers to IllegalHandler.
        // This way, if we ever run into a situation where an invalid/unknown opcode
        // is executed, this will be reported as a sandbox violation. This is
        // important as such crashes are typically the symptom of a bug that could
        // lead to arbitrary, attacker-controlled bytecode execution, which would
        // allow breaking out of the sandbox.
        let illegal_bytecode_handler = Builtins::code(builtins, builtin::IllegalHandler);
        for i in 0..Self::DISPATCH_TABLE_SIZE {
            *(&raw mut (*this).dispatch_table as *mut usize).offset(i as isize) =
                Code::instruction_start(illegal_bytecode_handler.arrow());
        }
        {
            rt::temp!(t, function_2);
            function_2::construct(t.p(), InterpreterInitializeClosure { this_: this, builtins });
            Self::for_each_bytecode(this, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterInitializeClosure {
    pub this_: *mut Interpreter,
    pub builtins: *mut Builtins,
}

impl InterpreterInitializeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, bytecode: Bytecode, operand_scale: OperandScale) {
        let builtin = builtin_index_from_bytecode(bytecode, operand_scale);
        let handler = Builtins::code((*this).builtins, builtin);
        Bytecodes::bytecode_has_handler(bytecode, operand_scale);
        Interpreter::set_bytecode_handler((*this).this_, bytecode, operand_scale, handler);
    }
}

impl Call<Bytecode, OperandScale> for InterpreterInitializeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, bytecode: Bytecode, operand_scale: OperandScale) {
        InterpreterInitializeClosure::call(this, bytecode, operand_scale)
    }
}

impl Interpreter {
    pub unsafe fn is_dispatch_table_initialized(this: *const Self) -> bool { (*this).dispatch_table[0] != NULL_ADDRESS }
}
