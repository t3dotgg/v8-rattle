// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/regexp.cc

use crate::include::v8_context::Context_Scope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{Isolate, Isolate_Scope};
use crate::include::v8_local_handle::HandleScope;
use crate::lib::__memory::allocator::allocator;
use crate::lib::string::{__string_hash_i8_allocator_i8, basic_string};
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::base::vector::{base_VectorOf_T_usize_249_128b5, base_Vector_d161b};
use crate::src::common::globals::allocation_type;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::objects::Object;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::regexp::regexp::RegExp;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

pub unsafe fn Test(
    isolate: *mut Isolate,
    regexp: DirectHandle<JSRegExp>,
    subject: DirectHandle<String_>,
    results_array: DirectHandle<RegExpMatchInfo>,
) {
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    // Exceptions will be swallowed by the try/catch above.
    let unused_tmp_array_for_use_macro: [Use; 1] =
        [Use::new::<MaybeDirectHandle<Object>>(&mut RegExp::Exec_Single(i_isolate, regexp, subject, 0, results_array))];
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
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, FuzzerSupport::GetContext(support));
    let _context_scope = rt::guard(context_scope);
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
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
    let maybe_source = MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(
        FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
            factory as *mut FactoryBase<Factory>,
            base_VectorOf_T_usize_249_128b5::<u8>(data, size),
            allocation_type::kYoung,
        ),
    );
    let mut source = DirectHandle::<String_>::new();
    if !maybe_source.internal_ToHandle_T_const_282_87837(&raw mut source) {
        crate::src::execution::isolate::Isolate::clear_exception(i_isolate);
        return 0;
    }
    rt::check!(
        !crate::src::execution::isolate::Isolate::has_exception(i_isolate),
        V8_Fatal,
        c"!i_isolate->has_exception()"
    );
    let results_array = RegExpMatchInfo::New(i_isolate, 2, allocation_type::kYoung);
    let one_byte = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
            factory as *mut FactoryBase<Factory>,
            base_Vector_d161b::<u8>::new_T_usize(LLVMFuzzerTestOneInput_one_byte_array.p() as *const u8, 6),
            allocation_type::kYoung,
        )
        .ToHandleChecked(),
    );
    let two_byte = DirectHandle::<String_>::internal_new_T_674_f08ef(
        Factory::NewStringFromTwoByte(
            factory,
            base_Vector_d161b::<u16>::new_T_usize(LLVMFuzzerTestOneInput_two_byte_array.p() as *const u16, 6),
            allocation_type::kYoung,
        )
        .ToHandleChecked(),
    );
    let mut regexp = DirectHandle::<JSRegExp>::new();
    {
        rt::check!(
            !crate::src::execution::isolate::Isolate::has_exception(i_isolate),
            V8_Fatal,
            c"!i_isolate->has_exception()"
        );
        rt::local!(try_catch_inner, TryCatch);
        TryCatch::ctor(try_catch_inner, isolate);
        let _try_catch_inner = rt::guard(try_catch_inner);
        // Create a string so that we can calculate a hash from the input data.
        rt::local!(str_, basic_string<i8>);
        <basic_string<i8>>::ctor_i8_ptr(str_, data as *const i8, size, rt::zeroed!(allocator<i8>));
        let _str = rt::guard(str_);
        let flag = <Flags<u32>>::base_new_T_8f479(
            (__string_hash_i8_allocator_i8 { _empty: 0 }.call(str_) % (LLVMFuzzerTestOneInput_kAllFlags + 1) as usize)
                as u32,
        );
        let maybe_regexp = JSRegExp::New(i_isolate, source, flag, JSRegExp::kNoBacktrackLimit);
        if !maybe_regexp.internal_ToHandle_T_const_282_87837(&raw mut regexp) {
            crate::src::execution::isolate::Isolate::clear_exception(i_isolate);
            return 0;
        }
    }
    Test(isolate, regexp, one_byte, results_array);
    Test(isolate, regexp, two_byte, results_array);
    Test(
        isolate,
        regexp,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
        ),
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
