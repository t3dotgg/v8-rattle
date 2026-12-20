// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/regexp.cc

use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{GarbageCollectionType, Isolate, IsolateScope};
use crate::include::v8_local_handle::HandleScope;
use crate::lib::memory::allocator;
use crate::lib::string::{__string_hash, basic_string};
use crate::src::base::flags::Flags;
use crate::src::base::logging::check;
use crate::src::base::macros::{Use, use_2};
use crate::src::base::vector::{ConstVector, vector_of_with_size};
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::js_regexp::{JSRegExp, JSRegExpFlag};
use crate::src::objects::objects::Object;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::string::String;
use crate::src::regexp::regexp::RegExp;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

pub unsafe fn test(
    isolate: *mut Isolate,
    regexp: DirectHandle<JSRegExp>,
    subject: DirectHandle<String>,
    results_array: DirectHandle<RegExpMatchInfo>,
) {
    rt::object!(try_catch = TryCatch::construct(isolate));
    let i_isolate = isolate as *mut isolate::Isolate;
    // Exceptions will be swallowed by the try/catch above.
    use_2!(Use::new::<MaybeDirectHandle<Object>>(&mut RegExp::exec_single(
        i_isolate,
        regexp,
        subject,
        0,
        results_array
    )));
}

#[cfg(feature = "v8_simple_regexp_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_regexp_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: *const u8, size: usize) -> i32 {
    let support = FuzzerSupport::get();
    let isolate = FuzzerSupport::get_isolate(support);
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context_scope = ContextScope::construct(FuzzerSupport::get_context(support)));
    rt::object!(try_catch = TryCatch::construct(isolate));
    let i_isolate = isolate as *mut isolate::Isolate;
    let factory = isolate::Isolate::factory(i_isolate);
    check!(!isolate::Isolate::has_exception(i_isolate), c"!i_isolate->has_exception()");
    if size > 2147483647 {
        return 0;
    }
    let maybe_source =
        MaybeDirectHandle::<String>::from_maybe_handle(FactoryBase::<Factory>::new_string_from_one_byte(
            factory as *mut FactoryBase<Factory>,
            vector_of_with_size::<*const u8, ConstVector<u8>>(data, size),
            AllocationType::Young,
        ));
    let mut source = DirectHandle::<String>::new();
    if !maybe_source.to_handle(&raw mut source) {
        isolate::Isolate::clear_exception(i_isolate);
        return 0;
    }
    check!(!isolate::Isolate::has_exception(i_isolate), c"!i_isolate->has_exception()");
    let results_array = RegExpMatchInfo::make(i_isolate, 2, AllocationType::Young);
    let one_byte = DirectHandle::<String>::from_handle(
        FactoryBase::<Factory>::new_string_from_one_byte(
            factory as *mut FactoryBase<Factory>,
            ConstVector::<u8>::with_data(ONE_BYTE_ARRAY.p() as *const u8, 6),
            AllocationType::Young,
        )
        .to_handle_checked(),
    );
    let two_byte = DirectHandle::<String>::from_handle(
        Factory::new_string_from_two_byte(
            factory,
            ConstVector::<u16>::with_data(TWO_BYTE_ARRAY.p() as *const u16, 6),
            AllocationType::Young,
        )
        .to_handle_checked(),
    );
    let mut regexp = DirectHandle::<JSRegExp>::new();
    {
        check!(!isolate::Isolate::has_exception(i_isolate), c"!i_isolate->has_exception()");
        rt::object!(try_catch_inner = TryCatch::construct(isolate));
        // Create a string so that we can calculate a hash from the input data.
        rt::object!(
            basic_string<i8>,
            str_ = <basic_string<i8>>::construct_with_s_and_n(data as *const i8, size, rt::zeroed!(allocator<i8>))
        );
        let flag = <Flags<JSRegExpFlag, u32>>::with_mask(
            (__string_hash { _empty: 0 }.call(str_) % (ALL_FLAGS + 1) as usize) as u32,
        );
        let maybe_regexp = JSRegExp::make(i_isolate, source, flag, JSRegExp::NO_BACKTRACK_LIMIT);
        if !maybe_regexp.to_handle(&raw mut regexp) {
            isolate::Isolate::clear_exception(i_isolate);
            return 0;
        }
    }
    test(isolate, regexp, one_byte, results_array);
    test(isolate, regexp, two_byte, results_array);
    test(
        isolate,
        regexp,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            factory as *mut FactoryBase<Factory>,
        )),
        results_array,
    );
    test(isolate, regexp, source, results_array);
    Isolate::request_garbage_collection_for_testing(isolate, GarbageCollectionType::FullGarbageCollection);
    check!(!isolate::Isolate::has_exception(i_isolate), c"!i_isolate->has_exception()");
    0
}

pub const ALL_FLAGS: i32 = 63;

pub static ONE_BYTE_ARRAY: rt::Const<[u8; 6]> = rt::Const::new([b'f', b'o', b'o', b'b', b'a', b'r']);

pub static TWO_BYTE_ARRAY: rt::Const<[u16; 6]> =
    rt::Const::new([b'f' as u16, 0xD83D, 0xDCA9, b'b' as u16, b'a' as u16, 0x2603]);
