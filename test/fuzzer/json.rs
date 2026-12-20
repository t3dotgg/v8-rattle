// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/json.cc

use crate::include::v8_context::Context_Scope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{Isolate, Isolate_Scope};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_ScriptOrigin_1};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

#[cfg(feature = "v8_simple_json_fuzzer")]
pub unsafe fn LLVMFuzzerInitialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::InitializeFuzzerSupport(argc, argv);
    0
}

#[cfg(feature = "v8_simple_json_fuzzer")]
pub unsafe fn LLVMFuzzerTestOneInput(data: *const u8, size: usize) -> i32 {
    // Ignore too long inputs as they tend to find OOM or timeouts, not real bugs.
    if size > (16i32 * 1024) as usize {
        return false as i32;
    }
    let support = FuzzerSupport::Get();
    let isolate = FuzzerSupport::GetIsolate(support);
    let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, FuzzerSupport::GetContext(support));
    let _context_scope = rt::guard(context_scope);
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    if size > 2147483647 {
        return 0;
    }
    let mut source = Local::<String_>::new();
    if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
        &String_::NewFromOneByte(isolate, data, new_string_type::kNormal, size as i32),
        &raw mut source,
    ) {
        return 0;
    }
    JSON::Parse(
        FuzzerSupport::GetContext(support),
        source,
        __Cr_optional_695cf::<ScriptOrigin, __optional_move_base_ScriptOrigin_1>::__Cr_new_nullopt_t_5c5bd(nullopt),
    )
    .IsEmpty();
    Isolate::RequestGarbageCollectionForTesting(isolate, Isolate::kFullGarbageCollection);
    0
}
