// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/parser.cc

use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{GarbageCollectionType, IsolateScope};
use crate::include::v8_local_handle::HandleScope;
use crate::lib::ctype::{isprint, isspace};
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::strong_alias::ReportStatisticsMode;
use crate::src::base::vector::vector_of_with_size;
use crate::src::common::globals::{AllocationType, ScriptEventType};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleString};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::parse_program;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn is_valid_input(data: Ptr<u8>, size: usize) -> bool {
    // Ignore too long inputs as they tend to find OOM or timeouts, not real bugs.
    if size > 2048 {
        return false;
    }
    rt::scoped!(vector<i8, allocator<i8>>, parentheses = vector::<i8, allocator<i8>>::new());
    let ptr = data.cast::<i8>();
    let mut i: usize = 0;
    while i != size {
        // Check that all characters in the data are valid.
        if isspace(*ptr.add(i) as i32) == 0 && isprint(*ptr.add(i) as i32) == 0 {
            return false;
        }
        // Check balance of parentheses in the data.
        match *ptr.add(i) as u8 {
            b'(' | b'[' | b'{' => {
                parentheses.push_back_copy(*ptr.add(i));
            }
            b')' => {
                if parentheses.empty() || *parentheses.back_mut() as u8 != b'(' {
                    return false;
                }
                parentheses.pop_back();
            }
            b']' => {
                if parentheses.empty() || *parentheses.back_mut() as u8 != b'[' {
                    return false;
                }
                parentheses.pop_back();
            }
            b'}' => {
                if parentheses.empty() || *parentheses.back_mut() as u8 != b'{' {
                    return false;
                }
                parentheses.pop_back();
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    parentheses.empty()
}

#[cfg(feature = "v8_simple_parser_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: Ptr<i32>, argv: Ptr<Ptr<Ptr<i8>>>) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_parser_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: Ptr<u8>, size: usize) -> i32 {
    if !is_valid_input(data, size) {
        return 0;
    }
    let support = FuzzerSupport::get();
    let isolate = support.get_isolate();
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context_scope = ContextScope::construct(support.get_context()));
    rt::object!(try_catch = TryCatch::construct(isolate));
    let i_isolate = isolate.cast::<Isolate>();
    let factory = i_isolate.factory();
    if size > 2147483647 {
        return 0;
    }
    let source = MaybeDirectHandle::from_maybe_handle(
        factory.new_string_from_one_byte(vector_of_with_size(data, size), AllocationType::Young),
    );
    if source.is_null() {
        return 0;
    }
    let script =
        factory.new_script(DirectHandleString::from_direct_handle(source.to_handle_checked()), ScriptEventType::Create);
    rt::scoped!(UnoptimizedCompileState, state = UnoptimizedCompileState::new());
    rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(i_isolate));
    let flags = UnoptimizedCompileFlags::for_script_compile(i_isolate, script.deref());
    rt::object!(info = ParseInfo::construct(i_isolate, flags, state.p(), reusable_state));
    if !parse_program(info, DirectHandle::from_handle(script), i_isolate, ReportStatisticsMode::new(true)) {
        info.pending_error_handler().prepare_errors(i_isolate, info.ast_value_factory());
        info.pending_error_handler().report_errors(i_isolate, script);
    }
    isolate.request_garbage_collection_for_testing(GarbageCollectionType::FullGarbageCollection);
    0
}
