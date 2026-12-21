// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/json.cc

use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{GarbageCollectionType, IsolateScope};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_primitive::{NewStringType, String};
use crate::lib::optional::{NULLOPT, OptionalScriptOrigin};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use rt::{Place as _, Ptr, Text as _};

#[cfg(feature = "v8_simple_json_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: Ptr<i32>, argv: Ptr<Ptr<Ptr<i8>>>) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_json_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: Ptr<u8>, size: usize) -> i32 {
    // Ignore too long inputs as they tend to find OOM or timeouts, not real bugs.
    if size > (16i32 * 1024) as usize {
        return false as i32;
    }
    let support = FuzzerSupport::get();
    let isolate = support.get_isolate();
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context_scope = ContextScope::construct(support.get_context()));
    rt::object!(try_catch = TryCatch::construct(isolate));
    if size > 2147483647 {
        return 0;
    }
    let mut source = Local::<String>::new();
    if !String::new_from_one_byte(isolate, data, NewStringType::Normal, size as i32).to_local(source.p()) {
        return 0;
    }
    JSON::parse(support.get_context(), source, OptionalScriptOrigin::from_nullopt_t(NULLOPT)).is_empty();
    isolate.request_garbage_collection_for_testing(GarbageCollectionType::FullGarbageCollection);
    0
}
