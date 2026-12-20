// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/json.cc

use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{GarbageCollectionType, Isolate, IsolateScope};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{NewStringType, String};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseScriptOrigin, optional_2};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

#[cfg(feature = "v8_simple_json_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_json_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: *const u8, size: usize) -> i32 {
    // Ignore too long inputs as they tend to find OOM or timeouts, not real bugs.
    if size > (16i32 * 1024) as usize {
        return false as i32;
    }
    let support = FuzzerSupport::get();
    let isolate = FuzzerSupport::get_isolate(support);
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context_scope = ContextScope::construct(FuzzerSupport::get_context(support)));
    rt::object!(try_catch = TryCatch::construct(isolate));
    if size > 2147483647 {
        return 0;
    }
    let mut source = Local::<String>::new();
    if !MaybeLocal::<String>::to_local(
        &String::new_from_one_byte(isolate, data, NewStringType::Normal, size as i32),
        &raw mut source,
    ) {
        return 0;
    }
    JSON::parse(
        FuzzerSupport::get_context(support),
        source,
        optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::from_nullopt_t(NULLOPT),
    )
    .is_empty();
    Isolate::request_garbage_collection_for_testing(isolate, GarbageCollectionType::FullGarbageCollection);
    0
}
