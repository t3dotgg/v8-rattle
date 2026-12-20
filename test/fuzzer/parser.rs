// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/parser.cc

use crate::include::v8_isolate;
use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{GarbageCollectionType, IsolateScope};
use crate::include::v8_local_handle::HandleScope;
use crate::lib::ctype::{isprint, isspace};
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::strong_alias::ReportStatisticsMode;
use crate::src::base::vector::{ConstVector, vector_of_with_size};
use crate::src::common::globals::{AllocationType, ScriptEventType};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::script::Script;
use crate::src::objects::string::String;
use crate::src::objects::union::Union;
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::parse_program;
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

pub unsafe fn is_valid_input(data: *const u8, size: usize) -> bool {
    // Ignore too long inputs as they tend to find OOM or timeouts, not real bugs.
    if size > 2048 {
        return false;
    }
    rt::scoped!(vector<i8, allocator<i8>>, parentheses = vector::<i8, allocator<i8>>::new());
    let ptr = data as *const i8;
    let mut i: usize = 0;
    while i != size {
        // Check that all characters in the data are valid.
        if isspace(*ptr.add(i) as i32) == 0 && isprint(*ptr.add(i) as i32) == 0 {
            return false;
        }
        // Check balance of parentheses in the data.
        match *ptr.add(i) as u8 {
            b'(' | b'[' | b'{' => {
                vector::<i8, allocator<i8>>::push_back_copy_4(&raw mut parentheses, *ptr.add(i));
            }
            b')' => {
                if vector::<i8, allocator<i8>>::empty(&raw const parentheses)
                    || *vector::<i8, allocator<i8>>::back_mut(&raw mut parentheses) as u8 != b'('
                {
                    return false;
                }
                vector::<i8, allocator<i8>>::pop_back(&raw mut parentheses);
            }
            b']' => {
                if vector::<i8, allocator<i8>>::empty(&raw const parentheses)
                    || *vector::<i8, allocator<i8>>::back_mut(&raw mut parentheses) as u8 != b'['
                {
                    return false;
                }
                vector::<i8, allocator<i8>>::pop_back(&raw mut parentheses);
            }
            b'}' => {
                if vector::<i8, allocator<i8>>::empty(&raw const parentheses)
                    || *vector::<i8, allocator<i8>>::back_mut(&raw mut parentheses) as u8 != b'{'
                {
                    return false;
                }
                vector::<i8, allocator<i8>>::pop_back(&raw mut parentheses);
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    vector::<i8, allocator<i8>>::empty(&raw const parentheses)
}

#[cfg(feature = "v8_simple_parser_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_parser_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: *const u8, size: usize) -> i32 {
    if !is_valid_input(data, size) {
        return 0;
    }
    let support = FuzzerSupport::get();
    let isolate = FuzzerSupport::get_isolate(support);
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context_scope = ContextScope::construct(FuzzerSupport::get_context(support)));
    rt::object!(try_catch = TryCatch::construct(isolate));
    let i_isolate = isolate as *mut Isolate;
    let factory = Isolate::factory(i_isolate);
    if size > 2147483647 {
        return 0;
    }
    let source = MaybeDirectHandle::<String>::from_maybe_handle(FactoryBase::<Factory>::new_string_from_one_byte(
        factory as *mut FactoryBase<Factory>,
        vector_of_with_size::<*const u8, ConstVector<u8>>(data, size),
        AllocationType::Young,
    ));
    if source.is_null() {
        return 0;
    }
    let script = FactoryBase::<Factory>::new_script(
        factory as *mut FactoryBase<Factory>,
        DirectHandle::<Union<String, Undefined>>::from_direct_handle(source.to_handle_checked()),
        ScriptEventType::Create,
    );
    rt::scoped!(UnoptimizedCompileState, state = UnoptimizedCompileState::new());
    rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(i_isolate));
    let flags = UnoptimizedCompileFlags::for_script_compile(i_isolate, script.deref());
    rt::object!(info = ParseInfo::construct(i_isolate, flags, &raw mut state, reusable_state));
    if !parse_program(info, DirectHandle::<Script>::from_handle(script), i_isolate, ReportStatisticsMode::new(true)) {
        PendingCompilationErrorHandler::prepare_errors::<Isolate, Factory>(
            ParseInfo::pending_error_handler(info),
            i_isolate,
            ParseInfo::ast_value_factory(info),
        );
        PendingCompilationErrorHandler::report_errors(ParseInfo::pending_error_handler(info), i_isolate, script);
    }
    v8_isolate::Isolate::request_garbage_collection_for_testing(isolate, GarbageCollectionType::FullGarbageCollection);
    0
}
