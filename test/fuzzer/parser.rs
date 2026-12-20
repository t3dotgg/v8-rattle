// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/parser.cc

use crate::include::v8_context::Context_Scope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate_Scope;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::ctype::{isprint, isspace};
use crate::src::base::strong_alias::ReportStatisticsMode;
use crate::src::base::vector::VectorOf_const_u8;
use crate::src::common::globals::{allocation_type, script_event_type};
use crate::src::copies::lib::__vector::vector::vector_i8;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_Script, DirectHandle_Union_String__Undefined};
use crate::src::handles::maybe_handles::MaybeDirectHandle_String_;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::ParseProgram;
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

pub unsafe fn IsValidInput(data: *const u8, size: usize) -> bool {
    // Ignore too long inputs as they tend to find OOM or timeouts, not real bugs.
    if size > 2048 {
        return false;
    }
    let mut parentheses = vector_i8::new();
    let _parentheses = rt::guard(&raw mut parentheses);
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
                vector_i8::__Cr_push_back_i8_ref_a5027(&raw mut parentheses, ptr.add(i));
            }
            b')' => {
                if vector_i8::empty(&raw const parentheses) || *vector_i8::back(&raw mut parentheses) as u8 != b'(' {
                    return false;
                }
                vector_i8::pop_back(&raw mut parentheses);
            }
            b']' => {
                if vector_i8::empty(&raw const parentheses) || *vector_i8::back(&raw mut parentheses) as u8 != b'[' {
                    return false;
                }
                vector_i8::pop_back(&raw mut parentheses);
            }
            b'}' => {
                if vector_i8::empty(&raw const parentheses) || *vector_i8::back(&raw mut parentheses) as u8 != b'{' {
                    return false;
                }
                vector_i8::pop_back(&raw mut parentheses);
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    vector_i8::empty(&raw const parentheses)
}

#[cfg(feature = "v8_simple_parser_fuzzer")]
pub unsafe fn LLVMFuzzerInitialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::InitializeFuzzerSupport(argc, argv);
    0
}

#[cfg(feature = "v8_simple_parser_fuzzer")]
pub unsafe fn LLVMFuzzerTestOneInput(data: *const u8, size: usize) -> i32 {
    if !IsValidInput(data, size) {
        return 0;
    }
    let support = FuzzerSupport::Get();
    let isolate = FuzzerSupport::GetIsolate(support);
    let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut context_scope = rt::room!(Context_Scope);
    Context_Scope::ctor(&raw mut context_scope, FuzzerSupport::GetContext(support));
    let _context_scope = rt::guard(&raw mut context_scope);
    let mut try_catch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut try_catch, isolate);
    let _try_catch = rt::guard(&raw mut try_catch);
    let i_isolate = isolate as *mut Isolate;
    let factory = Isolate::factory(i_isolate);
    if size > 2147483647 {
        return 0;
    }
    let source = MaybeDirectHandle_String_::new_String__MaybeHandle_String_(FactoryBase_Factory::NewStringFromOneByte(
        factory as *mut FactoryBase_Factory,
        VectorOf_const_u8(data, size),
        allocation_type::kYoung,
    ));
    if source.is_null() {
        return 0;
    }
    let script = FactoryBase_Factory::NewScript(
        factory as *mut FactoryBase_Factory,
        DirectHandle_Union_String__Undefined::new_String__DirectHandle_String_(source.ToHandleChecked()),
        script_event_type::kCreate,
    );
    let mut state = UnoptimizedCompileState::new();
    let _state = rt::guard(&raw mut state);
    rt::large!(reusable_state, ReusableUnoptimizedCompileState);
    ReusableUnoptimizedCompileState::ctor(reusable_state, i_isolate);
    let _reusable_state = rt::guard(reusable_state);
    let flags = UnoptimizedCompileFlags::ForScriptCompile(i_isolate, script.op_deref());
    rt::large!(info, ParseInfo);
    ParseInfo::ctor(info, i_isolate, flags, &raw mut state, reusable_state);
    let _info = rt::guard(info);
    if !ParseProgram(info, DirectHandle_Script::new_Script(script), i_isolate, ReportStatisticsMode::new(true)) {
        PendingCompilationErrorHandler::PrepareErrors_Isolate(
            ParseInfo::pending_error_handler(info),
            i_isolate,
            ParseInfo::ast_value_factory(info),
        );
        PendingCompilationErrorHandler::ReportErrors(ParseInfo::pending_error_handler(info), i_isolate, script);
    }
    crate::include::v8_isolate::Isolate::RequestGarbageCollectionForTesting(
        isolate,
        crate::include::v8_isolate::Isolate::kFullGarbageCollection,
    );
    0
}
