// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/parser.cc

use crate::include::v8_context::Context_Scope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate_Scope;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::__vector::vector::vector_i8;
use crate::lib::ctype::{isprint, isspace};
use crate::opaque::ReportStatisticsModeTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_VectorOf_T_usize_249_128b5;
use crate::src::common::globals::{allocation_type, script_event_type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandle_Union_String__Undefined};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::script::Script;
use crate::src::objects::string::String_;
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
                vector_i8::__Cr_push_back_T_7444b(&raw mut parentheses, *ptr.add(i));
            }
            b')' => {
                if vector_i8::empty(&raw const parentheses) || *vector_i8::back(&raw mut parentheses) as u8 != b'(' {
                    return false;
                }
                vector_i8::__Cr_pop_back_a6347(&raw mut parentheses);
            }
            b']' => {
                if vector_i8::empty(&raw const parentheses) || *vector_i8::back(&raw mut parentheses) as u8 != b'[' {
                    return false;
                }
                vector_i8::__Cr_pop_back_a6347(&raw mut parentheses);
            }
            b'}' => {
                if vector_i8::empty(&raw const parentheses) || *vector_i8::back(&raw mut parentheses) as u8 != b'{' {
                    return false;
                }
                vector_i8::__Cr_pop_back_a6347(&raw mut parentheses);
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
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, FuzzerSupport::GetContext(support));
    let _context_scope = rt::guard(context_scope);
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    let i_isolate = isolate as *mut Isolate;
    let factory = Isolate::factory(i_isolate);
    if size > 2147483647 {
        return 0;
    }
    let source = MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(
        FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
            factory as *mut FactoryBase<Factory>,
            base_VectorOf_T_usize_249_128b5::<u8>(data, size),
            allocation_type::kYoung,
        ),
    );
    if source.is_null() {
        return 0;
    }
    let script = FactoryBase::<Factory>::internal_NewScript_DirectHandle_Union_String__Undefined_ScriptEven_db99e(
        factory as *mut FactoryBase<Factory>,
        DirectHandle_Union_String__Undefined::new_T_669::<String_>(source.ToHandleChecked()),
        script_event_type::kCreate,
    );
    let mut state = UnoptimizedCompileState::new();
    let _state = rt::guard(&raw mut state);
    rt::local!(reusable_state, ReusableUnoptimizedCompileState);
    ReusableUnoptimizedCompileState::ctor(reusable_state, i_isolate);
    let _reusable_state = rt::guard(reusable_state);
    let flags = UnoptimizedCompileFlags::ForScriptCompile(i_isolate, script.internal_op_deref_const_a21ff());
    rt::local!(info, ParseInfo);
    ParseInfo::ctor(info, i_isolate, flags, &raw mut state, reusable_state);
    let _info = rt::guard(info);
    if !ParseProgram(
        info,
        DirectHandle::<Script>::internal_new_T_674_f08ef(script),
        i_isolate,
        StrongAlias::<ReportStatisticsModeTag, bool>::base_new_T_68e01(true),
    ) {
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
