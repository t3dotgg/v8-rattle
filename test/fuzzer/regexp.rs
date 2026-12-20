// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/regexp.cc

use crate::include::v8_context::Context_Scope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{Isolate, Isolate_Scope};
use crate::include::v8_local_handle::HandleScope;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::{__string_hash_i8_allocator_i8, hash_string, string};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::base::vector::{VectorOf_const_u8, Vector_const_u16, Vector_const_u8};
use crate::src::common::globals::allocation_type;
use crate::src::copies::base::flags::base_Flags_Flag_u32_bca5a;
use crate::src::handles::handles::{DirectHandle_JSRegExp, DirectHandle_RegExpMatchInfo, DirectHandle_String_};
use crate::src::handles::maybe_handles::MaybeDirectHandle_String_;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::regexp::regexp::RegExp;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

pub unsafe fn Test(
    isolate: *mut Isolate,
    regexp: DirectHandle_JSRegExp,
    subject: DirectHandle_String_,
    results_array: DirectHandle_RegExpMatchInfo,
) {
    let mut try_catch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut try_catch, isolate);
    let _try_catch = rt::guard(&raw mut try_catch);
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let unused_tmp_array_for_use_macro: [Use; 1] =
        [Use::new_MaybeDirectHandle_Object(&mut RegExp::Exec_Single(i_isolate, regexp, subject, 0, results_array))];
}

#[cfg(feature = "v8_simple_regexp_fuzzer")]
pub unsafe fn LLVMFuzzerInitialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::InitializeFuzzerSupport(argc, argv);
    0
}

#[cfg(feature = "v8_simple_regexp_fuzzer")]
pub unsafe fn LLVMFuzzerTestOneInput(data: *const u8, size: usize) -> i32 {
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
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let factory = crate::src::execution::isolate::Isolate::factory(i_isolate);
    rt::check!(
        !crate::src::execution::isolate::Isolate::has_exception(i_isolate),
        V8_Fatal,
        c"!i_isolate->has_exception()"
    );
    if size > 2147483647 {
        return 0;
    }
    let maybe_source =
        MaybeDirectHandle_String_::new_String__MaybeHandle_String_(FactoryBase_Factory::NewStringFromOneByte(
            factory as *mut FactoryBase_Factory,
            VectorOf_const_u8(data, size),
            allocation_type::kYoung,
        ));
    let mut source = DirectHandle_String_::new();
    if !maybe_source.ToHandle_String_(&raw mut source) {
        crate::src::execution::isolate::Isolate::clear_exception(i_isolate);
        return 0;
    }
    rt::check!(
        !crate::src::execution::isolate::Isolate::has_exception(i_isolate),
        V8_Fatal,
        c"!i_isolate->has_exception()"
    );
    let results_array = RegExpMatchInfo::New(i_isolate, 2, allocation_type::kYoung);
    let one_byte = DirectHandle_String_::new_String_(
        FactoryBase_Factory::NewStringFromOneByte(
            factory as *mut FactoryBase_Factory,
            Vector_const_u8::new_u8_ptr(LLVMFuzzerTestOneInput_one_byte_array.p() as *const u8, 6),
            allocation_type::kYoung,
        )
        .ToHandleChecked(),
    );
    let two_byte = DirectHandle_String_::new_String_(
        Factory::NewStringFromTwoByte(
            factory,
            Vector_const_u16::new_u16_ptr(LLVMFuzzerTestOneInput_two_byte_array.p() as *const u16, 6),
            allocation_type::kYoung,
        )
        .ToHandleChecked(),
    );
    let mut regexp = DirectHandle_JSRegExp::new();
    {
        rt::check!(
            !crate::src::execution::isolate::Isolate::has_exception(i_isolate),
            V8_Fatal,
            c"!i_isolate->has_exception()"
        );
        let mut try_catch_inner = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch_inner, isolate);
        let _try_catch_inner = rt::guard(&raw mut try_catch_inner);
        // Create a string so that we can calculate a hash from the input data.
        let mut str_ = rt::room!(string);
        string::ctor_i8_ptr(&raw mut str_, data as *const i8, size, rt::zeroed!(allocator_i8));
        let _str = rt::guard(&raw mut str_);
        let flag = base_Flags_Flag_u32_bca5a::new_u32(
            ((*(&mut rt::zeroed!(hash_string) as *mut hash_string as *const __string_hash_i8_allocator_i8))
                .call(&raw const str_)
                % (LLVMFuzzerTestOneInput_kAllFlags + 1) as usize) as u32,
        );
        let maybe_regexp = JSRegExp::New(i_isolate, source, flag, JSRegExp::kNoBacktrackLimit);
        if !maybe_regexp.ToHandle_JSRegExp(&raw mut regexp) {
            crate::src::execution::isolate::Isolate::clear_exception(i_isolate);
            return 0;
        }
    }
    Test(isolate, regexp, one_byte, results_array);
    Test(isolate, regexp, two_byte, results_array);
    Test(
        isolate,
        regexp,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            factory as *mut FactoryBase_Factory,
        )),
        results_array,
    );
    Test(isolate, regexp, source, results_array);
    Isolate::RequestGarbageCollectionForTesting(isolate, Isolate::kFullGarbageCollection);
    rt::check!(
        !crate::src::execution::isolate::Isolate::has_exception(i_isolate),
        V8_Fatal,
        c"!i_isolate->has_exception()"
    );
    0
}

pub const LLVMFuzzerTestOneInput_kAllFlags: i32 = 63;

pub static LLVMFuzzerTestOneInput_one_byte_array: rt::Const<[u8; 6]> =
    rt::Const::new([b'f', b'o', b'o', b'b', b'a', b'r']);

pub static LLVMFuzzerTestOneInput_two_byte_array: rt::Const<[u16; 6]> =
    rt::Const::new([b'f' as u16, 0xD83D, 0xDCA9, b'b' as u16, b'a' as u16, 0x2603]);
