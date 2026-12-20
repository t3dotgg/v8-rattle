// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-usecounters.cc

use crate::include::v8_context::ExtensionConfiguration;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::src::base::logging::{check_eq, check_gt, check_lt, check_ne};
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::test_::cctest::cctest::{CcTest, LocalContext, compile_run_str};

pub static GLOBAL_USE_COUNTS: rt::Global<*mut i32> = rt::Global::new(std::ptr::null_mut::<i32>());

pub unsafe fn mock_use_counter_callback(isolate: *mut Isolate, feature: UseCounterFeature) {
    let p = (*GLOBAL_USE_COUNTS.p()).offset(feature as isize);
    *p = (*p).wrapping_add(1);
}

pub unsafe fn mock_use_counter_callback_plain(p0: *mut Isolate, p1: u32) {
    mock_use_counter_callback(p0, UseCounterFeature::from_raw(p1))
}

pub unsafe fn test_assigment_expression_lhsis_call() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
        [0; UseCounterFeature::UseCounterFeatureCount as usize];
    *GLOBAL_USE_COUNTS.p() = &raw mut use_counts as *mut i32;
    Isolate::set_use_counter_callback(CcTest::isolate(), Some(mock_use_counter_callback_plain));
    // AssignmentExpressions whose LHS is not a call do not increment counters
    compile_run_str(c"function f(){ a = 0; a()[b] = 0; }".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::AssigmentExpressionLHSIsCallInSloppy as usize],
        c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInSloppy]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::AssigmentExpressionLHSIsCallInStrict as usize],
        c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInStrict]"
    );
    compile_run_str(c"function f(){ ++a; ++a()[b]; }".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::AssigmentExpressionLHSIsCallInSloppy as usize],
        c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInSloppy]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::AssigmentExpressionLHSIsCallInStrict as usize],
        c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInStrict]"
    );
    compile_run_str(c"function f(){ 'use strict'; a = 0; a()[b] = 0; }".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::AssigmentExpressionLHSIsCallInSloppy as usize],
        c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInSloppy]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::AssigmentExpressionLHSIsCallInStrict as usize],
        c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInStrict]"
    );
    compile_run_str(c"function f(){ 'use strict'; ++a; ++a()[b]; }".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::AssigmentExpressionLHSIsCallInSloppy as usize],
        c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInSloppy]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::AssigmentExpressionLHSIsCallInStrict as usize],
        c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInStrict]"
    );
    // AssignmentExpressions whose LHS is a call increment the sloppy counter.
    compile_run_str(c"function f(){ a() = 0; }".as_ptr());
    check_ne!(
        0,
        use_counts[UseCounterFeature::AssigmentExpressionLHSIsCallInSloppy as usize],
        c"0 != use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInSloppy]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::AssigmentExpressionLHSIsCallInStrict as usize],
        c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInStrict]"
    );
    use_counts[UseCounterFeature::AssigmentExpressionLHSIsCallInSloppy as usize] = 0;
    // UpdateExpressions whose LHS is a call increment the sloppy counter.
    compile_run_str(c"function f(){ ++a(); }".as_ptr());
    check_ne!(
        0,
        use_counts[UseCounterFeature::AssigmentExpressionLHSIsCallInSloppy as usize],
        c"0 != use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInSloppy]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::AssigmentExpressionLHSIsCallInStrict as usize],
        c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInStrict]"
    );
    use_counts[UseCounterFeature::AssigmentExpressionLHSIsCallInSloppy as usize] = 0;
    *GLOBAL_USE_COUNTS.p() = std::ptr::null_mut::<i32>();
}

pub static REGISTER_TEST_ASSIGMENT_EXPRESSION_LHSIS_CALL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_assigment_expression_lhsis_call() {
    CcTest::construct(
        REGISTER_TEST_ASSIGMENT_EXPRESSION_LHSIS_CALL.p(),
        Some(test_assigment_expression_lhsis_call),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"AssigmentExpressionLHSIsCall".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ASSIGMENT_EXPRESSION_LHSIS_CALL.p());
}

pub unsafe fn test_regexp_match_is_trueish_on_non_js_regexp() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
        [0; UseCounterFeature::UseCounterFeatureCount as usize];
    *GLOBAL_USE_COUNTS.p() = &raw mut use_counts as *mut i32;
    Isolate::set_use_counter_callback(CcTest::isolate(), Some(mock_use_counter_callback_plain));
    compile_run_str(c"new RegExp(/./); new RegExp('');".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::RegExpMatchIsTrueishOnNonJSRegExp as usize],
        c"0 == use_counts[v8::Isolate::kRegExpMatchIsTrueishOnNonJSRegExp]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::RegExpMatchIsFalseishOnJSRegExp as usize],
        c"0 == use_counts[v8::Isolate::kRegExpMatchIsFalseishOnJSRegExp]"
    );
    compile_run_str(c"let p = { [Symbol.match]: true }; new RegExp(p);".as_ptr());
    check_eq!(
        1,
        use_counts[UseCounterFeature::RegExpMatchIsTrueishOnNonJSRegExp as usize],
        c"1 == use_counts[v8::Isolate::kRegExpMatchIsTrueishOnNonJSRegExp]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::RegExpMatchIsFalseishOnJSRegExp as usize],
        c"0 == use_counts[v8::Isolate::kRegExpMatchIsFalseishOnJSRegExp]"
    );
    *GLOBAL_USE_COUNTS.p() = std::ptr::null_mut::<i32>();
}

pub static REGISTER_TEST_REGEXP_MATCH_IS_TRUEISH_ON_NON_JS_REGEXP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regexp_match_is_trueish_on_non_js_regexp() {
    CcTest::construct(
        REGISTER_TEST_REGEXP_MATCH_IS_TRUEISH_ON_NON_JS_REGEXP.p(),
        Some(test_regexp_match_is_trueish_on_non_js_regexp),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"RegExpMatchIsTrueishOnNonJSRegExp".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGEXP_MATCH_IS_TRUEISH_ON_NON_JS_REGEXP.p());
}

pub unsafe fn test_regexp_match_is_falseish_on_js_regexp() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
        [0; UseCounterFeature::UseCounterFeatureCount as usize];
    *GLOBAL_USE_COUNTS.p() = &raw mut use_counts as *mut i32;
    Isolate::set_use_counter_callback(CcTest::isolate(), Some(mock_use_counter_callback_plain));
    compile_run_str(c"new RegExp(/./); new RegExp('');".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::RegExpMatchIsTrueishOnNonJSRegExp as usize],
        c"0 == use_counts[v8::Isolate::kRegExpMatchIsTrueishOnNonJSRegExp]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::RegExpMatchIsFalseishOnJSRegExp as usize],
        c"0 == use_counts[v8::Isolate::kRegExpMatchIsFalseishOnJSRegExp]"
    );
    compile_run_str(c"let p = /./; p[Symbol.match] = false; new RegExp(p);".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::RegExpMatchIsTrueishOnNonJSRegExp as usize],
        c"0 == use_counts[v8::Isolate::kRegExpMatchIsTrueishOnNonJSRegExp]"
    );
    check_eq!(
        1,
        use_counts[UseCounterFeature::RegExpMatchIsFalseishOnJSRegExp as usize],
        c"1 == use_counts[v8::Isolate::kRegExpMatchIsFalseishOnJSRegExp]"
    );
    *GLOBAL_USE_COUNTS.p() = std::ptr::null_mut::<i32>();
}

pub static REGISTER_TEST_REGEXP_MATCH_IS_FALSEISH_ON_JS_REGEXP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regexp_match_is_falseish_on_js_regexp() {
    CcTest::construct(
        REGISTER_TEST_REGEXP_MATCH_IS_FALSEISH_ON_JS_REGEXP.p(),
        Some(test_regexp_match_is_falseish_on_js_regexp),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"RegExpMatchIsFalseishOnJSRegExp".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGEXP_MATCH_IS_FALSEISH_ON_JS_REGEXP.p());
}

pub unsafe fn test_object_prototype_has_elements() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
        [0; UseCounterFeature::UseCounterFeatureCount as usize];
    *GLOBAL_USE_COUNTS.p() = &raw mut use_counts as *mut i32;
    Isolate::set_use_counter_callback(CcTest::isolate(), Some(mock_use_counter_callback_plain));
    compile_run_str(c"var o = {}; o[1] = 2;".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::ObjectPrototypeHasElements as usize],
        c"0 == use_counts[v8::Isolate::kObjectPrototypeHasElements]"
    );
    compile_run_str(c"var o = {}; var p = {}; o.__proto__ = p; p[1] = 2;".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::ObjectPrototypeHasElements as usize],
        c"0 == use_counts[v8::Isolate::kObjectPrototypeHasElements]"
    );
    compile_run_str(c"Object.prototype[0] = 2;".as_ptr());
    check_eq!(
        1,
        use_counts[UseCounterFeature::ObjectPrototypeHasElements as usize],
        c"1 == use_counts[v8::Isolate::kObjectPrototypeHasElements]"
    );
    *GLOBAL_USE_COUNTS.p() = std::ptr::null_mut::<i32>();
}

pub static REGISTER_TEST_OBJECT_PROTOTYPE_HAS_ELEMENTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_object_prototype_has_elements() {
    CcTest::construct(
        REGISTER_TEST_OBJECT_PROTOTYPE_HAS_ELEMENTS.p(),
        Some(test_object_prototype_has_elements),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"ObjectPrototypeHasElements".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OBJECT_PROTOTYPE_HAS_ELEMENTS.p());
}

pub unsafe fn test_holey_array_readthrough() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
        [0; UseCounterFeature::UseCounterFeatureCount as usize];
    *GLOBAL_USE_COUNTS.p() = &raw mut use_counts as *mut i32;
    Isolate::set_use_counter_callback(CcTest::isolate(), Some(mock_use_counter_callback_plain));
    // No readthrough: own property.
    compile_run_str(c"var x = [1]; x[0];".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::HoleyArrayReadthrough as usize],
        c"0 == use_counts[v8::Isolate::kHoleyArrayReadthrough]"
    );
    // Readthrough: hole in array, value on prototype.
    compile_run_str(c"var x = [,1]; x.__proto__ = [2]; x[0];".as_ptr());
    check_eq!(
        1,
        use_counts[UseCounterFeature::HoleyArrayReadthrough as usize],
        c"1 == use_counts[v8::Isolate::kHoleyArrayReadthrough]"
    );
    use_counts[UseCounterFeature::HoleyArrayReadthrough as usize] = 0;
    // Readthrough: hole in array, no value on Object.prototype.
    compile_run_str(c"var x = [,1]; x[0];".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::HoleyArrayReadthrough as usize],
        c"0 == use_counts[v8::Isolate::kHoleyArrayReadthrough]"
    );
    use_counts[UseCounterFeature::HoleyArrayReadthrough as usize] = 0;
    // Readthrough: hole in array, value on Object.prototype.
    compile_run_str(c"var x = [,1]; Object.prototype[0] = 3; x[0];".as_ptr());
    check_eq!(
        1,
        use_counts[UseCounterFeature::HoleyArrayReadthrough as usize],
        c"1 == use_counts[v8::Isolate::kHoleyArrayReadthrough]"
    );
    use_counts[UseCounterFeature::HoleyArrayReadthrough as usize] = 0;
    // Readthrough: named property
    compile_run_str(c"var x = []; Object.prototype.a = 3; x.a;".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::HoleyArrayReadthrough as usize],
        c"0 == use_counts[v8::Isolate::kHoleyArrayReadthrough]"
    );
    use_counts[UseCounterFeature::HoleyArrayReadthrough as usize] = 0;
    // No readthrough: not a JSArray.
    compile_run_str(c"var x = {length: 1}; x.__proto__ = [4]; x[0];".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::HoleyArrayReadthrough as usize],
        c"0 == use_counts[v8::Isolate::kHoleyArrayReadthrough]"
    );
    *GLOBAL_USE_COUNTS.p() = std::ptr::null_mut::<i32>();
}

pub static REGISTER_TEST_HOLEY_ARRAY_READTHROUGH: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_holey_array_readthrough() {
    CcTest::construct(
        REGISTER_TEST_HOLEY_ARRAY_READTHROUGH.p(),
        Some(test_holey_array_readthrough),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"HoleyArrayReadthrough".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HOLEY_ARRAY_READTHROUGH.p());
}

pub unsafe fn test_array_prototype_has_elements() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
        [0; UseCounterFeature::UseCounterFeatureCount as usize];
    *GLOBAL_USE_COUNTS.p() = &raw mut use_counts as *mut i32;
    Isolate::set_use_counter_callback(CcTest::isolate(), Some(mock_use_counter_callback_plain));
    compile_run_str(c"var a = []; a[1] = 2;".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::ArrayPrototypeHasElements as usize],
        c"0 == use_counts[v8::Isolate::kArrayPrototypeHasElements]"
    );
    compile_run_str(c"var a = []; var p = []; a.__proto__ = p; p[1] = 2;".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::ArrayPrototypeHasElements as usize],
        c"0 == use_counts[v8::Isolate::kArrayPrototypeHasElements]"
    );
    compile_run_str(c"Array.prototype[1] = 2;".as_ptr());
    check_eq!(
        1,
        use_counts[UseCounterFeature::ArrayPrototypeHasElements as usize],
        c"1 == use_counts[v8::Isolate::kArrayPrototypeHasElements]"
    );
    *GLOBAL_USE_COUNTS.p() = std::ptr::null_mut::<i32>();
}

pub static REGISTER_TEST_ARRAY_PROTOTYPE_HAS_ELEMENTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_array_prototype_has_elements() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_PROTOTYPE_HAS_ELEMENTS.p(),
        Some(test_array_prototype_has_elements),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"ArrayPrototypeHasElements".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_PROTOTYPE_HAS_ELEMENTS.p());
}

pub unsafe fn test_regexp_match_all_use_counters() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
        [0; UseCounterFeature::UseCounterFeatureCount as usize];
    *GLOBAL_USE_COUNTS.p() = &raw mut use_counts as *mut i32;
    Isolate::set_use_counter_callback(CcTest::isolate(), Some(mock_use_counter_callback_plain));
    // Normal RegExp matchAll: neither counter is triggered.
    compile_run_str(c"/a/g[Symbol.matchAll]('a');".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::RegExpCustomSpecies as usize],
        c"0 == use_counts[v8::Isolate::kRegExpCustomSpecies]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::RegExpMatcherFlagsMismatch as usize],
        c"0 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]"
    );
    // Object without custom species:
    compile_run_str(
        c"const re0 = { flags: 'g', constructor: RegExp };RegExp.prototype[Symbol.matchAll].call(re0, 'a');".as_ptr(),
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::RegExpCustomSpecies as usize],
        c"0 == use_counts[v8::Isolate::kRegExpCustomSpecies]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::RegExpMatcherFlagsMismatch as usize],
        c"0 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]"
    );
    // Custom species returning a global RegExp:
    compile_run_str(c"function CustomSpecies(pattern, flags) { return new RegExp(pattern, flags); }const re1 = { flags: 'g', constructor: { [Symbol.species]: CustomSpecies } };RegExp.prototype[Symbol.matchAll].call(re1, 'a');".as_ptr());
    check_eq!(
        1,
        use_counts[UseCounterFeature::RegExpCustomSpecies as usize],
        c"1 == use_counts[v8::Isolate::kRegExpCustomSpecies]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::RegExpMatcherFlagsMismatch as usize],
        c"0 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]"
    );
    // Custom species returning a non-global RegExp:
    compile_run_str(c"function NonGlobalSpecies() { return /(?:)/; }const re2 = { flags: 'g', constructor: { [Symbol.species]: NonGlobalSpecies } };RegExp.prototype[Symbol.matchAll].call(re2, 'a');".as_ptr());
    check_eq!(
        2,
        use_counts[UseCounterFeature::RegExpCustomSpecies as usize],
        c"2 == use_counts[v8::Isolate::kRegExpCustomSpecies]"
    );
    check_eq!(
        1,
        use_counts[UseCounterFeature::RegExpMatcherFlagsMismatch as usize],
        c"1 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]"
    );
    // Custom species returning global RegExp with mismatched unicode flag:
    compile_run_str(c"function NonUnicodeSpecies() { return /a/g; }const re3 = { flags: 'gu', constructor: { [Symbol.species]: NonUnicodeSpecies } };RegExp.prototype[Symbol.matchAll].call(re3, 'a');".as_ptr());
    check_eq!(
        3,
        use_counts[UseCounterFeature::RegExpCustomSpecies as usize],
        c"3 == use_counts[v8::Isolate::kRegExpCustomSpecies]"
    );
    check_eq!(
        2,
        use_counts[UseCounterFeature::RegExpMatcherFlagsMismatch as usize],
        c"2 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]"
    );
    // Custom species returning global RegExp when receiver is non-global:
    compile_run_str(c"function GlobalSpecies() { return /a/g; }const re4 = { flags: '', constructor: { [Symbol.species]: GlobalSpecies } };RegExp.prototype[Symbol.matchAll].call(re4, 'a');".as_ptr());
    check_eq!(
        4,
        use_counts[UseCounterFeature::RegExpCustomSpecies as usize],
        c"4 == use_counts[v8::Isolate::kRegExpCustomSpecies]"
    );
    check_eq!(
        3,
        use_counts[UseCounterFeature::RegExpMatcherFlagsMismatch as usize],
        c"3 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]"
    );
    *GLOBAL_USE_COUNTS.p() = std::ptr::null_mut::<i32>();
}

pub static REGISTER_TEST_REGEXP_MATCH_ALL_USE_COUNTERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regexp_match_all_use_counters() {
    CcTest::construct(
        REGISTER_TEST_REGEXP_MATCH_ALL_USE_COUNTERS.p(),
        Some(test_regexp_match_all_use_counters),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"RegExpMatchAllUseCounters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGEXP_MATCH_ALL_USE_COUNTERS.p());
}

pub unsafe fn test_regexp_split_use_counters() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
        [0; UseCounterFeature::UseCounterFeatureCount as usize];
    *GLOBAL_USE_COUNTS.p() = &raw mut use_counts as *mut i32;
    Isolate::set_use_counter_callback(CcTest::isolate(), Some(mock_use_counter_callback_plain));
    // Normal RegExp split: neither counter is triggered.
    compile_run_str(c"/a/[Symbol.split]('a-a');".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::RegExpCustomSpecies as usize],
        c"0 == use_counts[v8::Isolate::kRegExpCustomSpecies]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::RegExpMatcherFlagsMismatch as usize],
        c"0 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]"
    );
    // Custom species returning a sticky RegExp:
    compile_run_str(c"function CustomSpecies(pattern, flags) { return new RegExp(pattern, flags); }const re1 = { flags: '', constructor: { [Symbol.species]: CustomSpecies } };RegExp.prototype[Symbol.split].call(re1, 'a-a');".as_ptr());
    check_eq!(
        1,
        use_counts[UseCounterFeature::RegExpCustomSpecies as usize],
        c"1 == use_counts[v8::Isolate::kRegExpCustomSpecies]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::RegExpMatcherFlagsMismatch as usize],
        c"0 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]"
    );
    // Custom species returning a non-sticky RegExp:
    compile_run_str(c"function NonStickySpecies() { return /a/; }const re2 = { flags: '', constructor: { [Symbol.species]: NonStickySpecies } };RegExp.prototype[Symbol.split].call(re2, 'a-a');".as_ptr());
    check_eq!(
        2,
        use_counts[UseCounterFeature::RegExpCustomSpecies as usize],
        c"2 == use_counts[v8::Isolate::kRegExpCustomSpecies]"
    );
    check_eq!(
        1,
        use_counts[UseCounterFeature::RegExpMatcherFlagsMismatch as usize],
        c"1 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]"
    );
    // Custom species returning sticky RegExp with mismatched unicode flag:
    compile_run_str(c"function NonUnicodeSplitSpecies() { return /a/y; }const re3 = { flags: 'u', constructor: { [Symbol.species]: NonUnicodeSplitSpecies } };RegExp.prototype[Symbol.split].call(re3, 'a-a');".as_ptr());
    check_eq!(
        3,
        use_counts[UseCounterFeature::RegExpCustomSpecies as usize],
        c"3 == use_counts[v8::Isolate::kRegExpCustomSpecies]"
    );
    check_eq!(
        2,
        use_counts[UseCounterFeature::RegExpMatcherFlagsMismatch as usize],
        c"2 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]"
    );
    *GLOBAL_USE_COUNTS.p() = std::ptr::null_mut::<i32>();
}

pub static REGISTER_TEST_REGEXP_SPLIT_USE_COUNTERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regexp_split_use_counters() {
    CcTest::construct(
        REGISTER_TEST_REGEXP_SPLIT_USE_COUNTERS.p(),
        Some(test_regexp_split_use_counters),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"RegExpSplitUseCounters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGEXP_SPLIT_USE_COUNTERS.p());
}

pub unsafe fn test_bigint() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
        [0; UseCounterFeature::UseCounterFeatureCount as usize];
    *GLOBAL_USE_COUNTS.p() = &raw mut use_counts as *mut i32;
    Isolate::set_use_counter_callback(CcTest::isolate(), Some(mock_use_counter_callback_plain));
    compile_run_str(c"1 + 2; '123'; new Int32Array(1); new Float64Array(1);".as_ptr());
    check_eq!(0, use_counts[UseCounterFeature::BigInt as usize], c"0 == use_counts[v8::Isolate::kBigInt]");
    compile_run_str(c"123n;".as_ptr());
    check_lt!(0, use_counts[UseCounterFeature::BigInt as usize], c"0 < use_counts[v8::Isolate::kBigInt]");
    use_counts[UseCounterFeature::BigInt as usize] = 0;
    compile_run_str(c"function f() { return 456n; } f();".as_ptr());
    check_lt!(0, use_counts[UseCounterFeature::BigInt as usize], c"0 < use_counts[v8::Isolate::kBigInt]");
    use_counts[UseCounterFeature::BigInt as usize] = 0;
    compile_run_str(c"BigInt(123);".as_ptr());
    check_eq!(1, use_counts[UseCounterFeature::BigInt as usize], c"1 == use_counts[v8::Isolate::kBigInt]");
    use_counts[UseCounterFeature::BigInt as usize] = 0;
    compile_run_str(c"BigInt('456');".as_ptr());
    check_eq!(1, use_counts[UseCounterFeature::BigInt as usize], c"1 == use_counts[v8::Isolate::kBigInt]");
    use_counts[UseCounterFeature::BigInt as usize] = 0;
    compile_run_str(c"new BigInt64Array(1);".as_ptr());
    check_eq!(1, use_counts[UseCounterFeature::BigInt as usize], c"1 == use_counts[v8::Isolate::kBigInt]");
    use_counts[UseCounterFeature::BigInt as usize] = 0;
    compile_run_str(c"new BigUint64Array(1);".as_ptr());
    check_eq!(1, use_counts[UseCounterFeature::BigInt as usize], c"1 == use_counts[v8::Isolate::kBigInt]");
    use_counts[UseCounterFeature::BigInt as usize] = 0;
    *GLOBAL_USE_COUNTS.p() = std::ptr::null_mut::<i32>();
}

pub static REGISTER_TEST_BIGINT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_bigint() {
    CcTest::construct(
        REGISTER_TEST_BIGINT.p(),
        Some(test_bigint),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"BigInt".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BIGINT.p());
}

pub unsafe fn test_extending_non_extensible_with_private() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
        [0; UseCounterFeature::UseCounterFeatureCount as usize];
    *GLOBAL_USE_COUNTS.p() = &raw mut use_counts as *mut i32;
    Isolate::set_use_counter_callback(CcTest::isolate(), Some(mock_use_counter_callback_plain));
    // When flag is disabled, extending non-extensible objects with private fields
    // increments ExtendingNonExtensibleWithPrivate. Extending a proxy with an
    // isExtensible trap increments ExtendingNonExtensibleWithPrivateProxyTrap.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).js_nonextensible_applies_to_private, false);
    compile_run_str(c"class Base { constructor(o) { return o; } }\nclass SubField extends Base { #x = 1; constructor(o) { super(o); } }\nclass SubMethod extends Base {\n  #m() {}\n  constructor(o) { const fn = () => super(o); fn(); }\n}\nnew SubField({});\nnew SubMethod({});\n".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]"
    );
    compile_run_str(c"new SubField(Object.preventExtensions({}));\n".as_ptr());
    check_gt!(
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize],
        0,
        c"use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate] > 0"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]"
    );
    use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize] = 0;
    compile_run_str(c"new SubField(new Proxy({}, {}));\n".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]"
    );
    compile_run_str(c"new SubField(new Proxy({}, { isExtensible() { return true; } }));\n".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]"
    );
    check_gt!(
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize],
        0,
        c"use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap] > 0"
    );
    use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize] = 0;
    // Handler with an accessor must not trigger the accessor getter.
    compile_run_str(c"new SubField(new Proxy({}, { get isExtensible() { throw new Error(); } }));\n".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]"
    );
    compile_run_str(c"new SubMethod(Object.preventExtensions({}));\n".as_ptr());
    check_gt!(
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize],
        0,
        c"use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate] > 0"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]"
    );
    use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize] = 0;
    compile_run_str(c"new SubMethod(new Proxy({}, {}));\n".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]"
    );
    compile_run_str(c"new SubMethod(new Proxy({}, { isExtensible() { return true; } }));\n".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]"
    );
    check_gt!(
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize],
        0,
        c"use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap] > 0"
    );
    use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize] = 0;
    // When flag is enabled, attempting to extend non-extensible objects with
    // private fields also increments ExtendingNonExtensibleWithPrivate, and
    // proxies with an isExtensible trap increment
    // ExtendingNonExtensibleWithPrivateProxyTrap.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).js_nonextensible_applies_to_private, true);
    compile_run_str(c"class Base2 { constructor(o) { return o; } }\nclass SubField2 extends Base2 { #x = 1; constructor(o) { super(o); } }\nclass SubMethod2 extends Base2 {\n  #m() {}\n  constructor(o) { const fn = () => super(o); fn(); }\n}\n".as_ptr());
    compile_run_str(c"try { new SubField2(Object.preventExtensions({})); } catch (e) {}\n".as_ptr());
    check_gt!(
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize],
        0,
        c"use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate] > 0"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]"
    );
    use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize] = 0;
    compile_run_str(c"try { new SubField2(new Proxy({}, {})); } catch (e) {}\n".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]"
    );
    compile_run_str(
        c"try { new SubField2(new Proxy({}, { isExtensible() { return true; } })); } catch (e) {}\n".as_ptr(),
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]"
    );
    check_gt!(
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize],
        0,
        c"use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap] > 0"
    );
    use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize] = 0;
    compile_run_str(c"try { new SubMethod2(Object.preventExtensions({})); } catch (e) {}\n".as_ptr());
    check_gt!(
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize],
        0,
        c"use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate] > 0"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]"
    );
    use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize] = 0;
    compile_run_str(c"try { new SubMethod2(new Proxy({}, {})); } catch (e) {}\n".as_ptr());
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]"
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]"
    );
    compile_run_str(
        c"try { new SubMethod2(new Proxy({}, { isExtensible() { return true; } })); } catch (e) {}\n".as_ptr(),
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivate as usize],
        c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]"
    );
    check_gt!(
        use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize],
        0,
        c"use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap] > 0"
    );
    use_counts[UseCounterFeature::ExtendingNonExtensibleWithPrivateProxyTrap as usize] = 0;
    *GLOBAL_USE_COUNTS.p() = std::ptr::null_mut::<i32>();
}

pub static REGISTER_TEST_EXTENDING_NON_EXTENSIBLE_WITH_PRIVATE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_extending_non_extensible_with_private() {
    CcTest::construct(
        REGISTER_TEST_EXTENDING_NON_EXTENSIBLE_WITH_PRIVATE.p(),
        Some(test_extending_non_extensible_with_private),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"ExtendingNonExtensibleWithPrivate".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXTENDING_NON_EXTENSIBLE_WITH_PRIVATE.p());
}
