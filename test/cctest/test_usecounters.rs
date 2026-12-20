// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-usecounters.cc

use crate::include::v8_context::ExtensionConfiguration;
use crate::include::v8_isolate::{Isolate, Isolate_UseCounterFeature};
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::src::base::logging::{CmpGTImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::copies::base::logging::CmpNEImpl_i32_i32;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::test_::cctest::cctest::{CcTest, CompileRun, LocalContext};

pub static global_use_counts: rt::Global<*mut i32> = rt::Global::new(std::ptr::null_mut::<i32>());

pub unsafe fn MockUseCounterCallback(isolate: *mut Isolate, feature: Isolate_UseCounterFeature) {
    let p_1 = (*global_use_counts.p()).offset(feature as isize);
    *p_1 = (*p_1).wrapping_add(1);
}

pub unsafe fn TestAssigmentExpressionLHSIsCall() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let mut use_counts: [i32; Isolate::kUseCounterFeatureCount as usize] =
        [0; Isolate::kUseCounterFeatureCount as usize];
    *global_use_counts.p() = &raw mut use_counts as *mut i32;
    Isolate::SetUseCounterCallback(CcTest::isolate(), Some(MockUseCounterCallback));
    // AssignmentExpressions whose LHS is not a call do not increment counters
    CompileRun(c"function f(){ a = 0; a()[b] = 0; }".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[36]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInSloppy]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[37]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInStrict]");
    CompileRun(c"function f(){ ++a; ++a()[b]; }".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[36]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInSloppy]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[37]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInStrict]");
    CompileRun(c"function f(){ 'use strict'; a = 0; a()[b] = 0; }".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[36]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInSloppy]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[37]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInStrict]");
    CompileRun(c"function f(){ 'use strict'; ++a; ++a()[b]; }".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[36]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInSloppy]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[37]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInStrict]");
    // AssignmentExpressions whose LHS is a call increment the sloppy counter.
    CompileRun(c"function f(){ a() = 0; }".as_ptr());
    let _cmp = CmpNEImpl_i32_i32(0, use_counts[36]);
    rt::check!(_cmp, V8_Fatal, c"0 != use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInSloppy]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[37]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInStrict]");
    use_counts[36] = 0;
    // UpdateExpressions whose LHS is a call increment the sloppy counter.
    CompileRun(c"function f(){ ++a(); }".as_ptr());
    let _cmp = CmpNEImpl_i32_i32(0, use_counts[36]);
    rt::check!(_cmp, V8_Fatal, c"0 != use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInSloppy]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[37]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kAssigmentExpressionLHSIsCallInStrict]");
    use_counts[36] = 0;
    *global_use_counts.p() = std::ptr::null_mut::<i32>();
}

pub static register_test_AssigmentExpressionLHSIsCall: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_AssigmentExpressionLHSIsCall() {
    CcTest::ctor(
        register_test_AssigmentExpressionLHSIsCall.p(),
        Some(TestAssigmentExpressionLHSIsCall),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"AssigmentExpressionLHSIsCall".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_AssigmentExpressionLHSIsCall.p());
}

pub unsafe fn TestRegExpMatchIsTrueishOnNonJSRegExp() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let mut use_counts: [i32; Isolate::kUseCounterFeatureCount as usize] =
        [0; Isolate::kUseCounterFeatureCount as usize];
    *global_use_counts.p() = &raw mut use_counts as *mut i32;
    Isolate::SetUseCounterCallback(CcTest::isolate(), Some(MockUseCounterCallback));
    CompileRun(c"new RegExp(/./); new RegExp('');".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[72]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpMatchIsTrueishOnNonJSRegExp]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[73]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpMatchIsFalseishOnJSRegExp]");
    CompileRun(c"let p = { [Symbol.match]: true }; new RegExp(p);".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[72]);
    rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kRegExpMatchIsTrueishOnNonJSRegExp]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[73]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpMatchIsFalseishOnJSRegExp]");
    *global_use_counts.p() = std::ptr::null_mut::<i32>();
}

pub static register_test_RegExpMatchIsTrueishOnNonJSRegExp: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_RegExpMatchIsTrueishOnNonJSRegExp() {
    CcTest::ctor(
        register_test_RegExpMatchIsTrueishOnNonJSRegExp.p(),
        Some(TestRegExpMatchIsTrueishOnNonJSRegExp),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"RegExpMatchIsTrueishOnNonJSRegExp".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_RegExpMatchIsTrueishOnNonJSRegExp.p());
}

pub unsafe fn TestRegExpMatchIsFalseishOnJSRegExp() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let mut use_counts: [i32; Isolate::kUseCounterFeatureCount as usize] =
        [0; Isolate::kUseCounterFeatureCount as usize];
    *global_use_counts.p() = &raw mut use_counts as *mut i32;
    Isolate::SetUseCounterCallback(CcTest::isolate(), Some(MockUseCounterCallback));
    CompileRun(c"new RegExp(/./); new RegExp('');".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[72]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpMatchIsTrueishOnNonJSRegExp]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[73]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpMatchIsFalseishOnJSRegExp]");
    CompileRun(c"let p = /./; p[Symbol.match] = false; new RegExp(p);".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[72]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpMatchIsTrueishOnNonJSRegExp]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[73]);
    rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kRegExpMatchIsFalseishOnJSRegExp]");
    *global_use_counts.p() = std::ptr::null_mut::<i32>();
}

pub static register_test_RegExpMatchIsFalseishOnJSRegExp: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_RegExpMatchIsFalseishOnJSRegExp() {
    CcTest::ctor(
        register_test_RegExpMatchIsFalseishOnJSRegExp.p(),
        Some(TestRegExpMatchIsFalseishOnJSRegExp),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"RegExpMatchIsFalseishOnJSRegExp".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_RegExpMatchIsFalseishOnJSRegExp.p());
}

pub unsafe fn TestObjectPrototypeHasElements() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let mut use_counts: [i32; Isolate::kUseCounterFeatureCount as usize] =
        [0; Isolate::kUseCounterFeatureCount as usize];
    *global_use_counts.p() = &raw mut use_counts as *mut i32;
    Isolate::SetUseCounterCallback(CcTest::isolate(), Some(MockUseCounterCallback));
    CompileRun(c"var o = {}; o[1] = 2;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[84]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kObjectPrototypeHasElements]");
    CompileRun(c"var o = {}; var p = {}; o.__proto__ = p; p[1] = 2;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[84]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kObjectPrototypeHasElements]");
    CompileRun(c"Object.prototype[0] = 2;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[84]);
    rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kObjectPrototypeHasElements]");
    *global_use_counts.p() = std::ptr::null_mut::<i32>();
}

pub static register_test_ObjectPrototypeHasElements: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ObjectPrototypeHasElements() {
    CcTest::ctor(
        register_test_ObjectPrototypeHasElements.p(),
        Some(TestObjectPrototypeHasElements),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"ObjectPrototypeHasElements".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ObjectPrototypeHasElements.p());
}

pub unsafe fn TestHoleyArrayReadthrough() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let mut use_counts: [i32; Isolate::kUseCounterFeatureCount as usize] =
        [0; Isolate::kUseCounterFeatureCount as usize];
    *global_use_counts.p() = &raw mut use_counts as *mut i32;
    Isolate::SetUseCounterCallback(CcTest::isolate(), Some(MockUseCounterCallback));
    // No readthrough: own property.
    CompileRun(c"var x = [1]; x[0];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[185]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kHoleyArrayReadthrough]");
    // Readthrough: hole in array, value on prototype.
    CompileRun(c"var x = [,1]; x.__proto__ = [2]; x[0];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[185]);
    rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kHoleyArrayReadthrough]");
    use_counts[185] = 0;
    // Readthrough: hole in array, no value on Object.prototype.
    CompileRun(c"var x = [,1]; x[0];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[185]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kHoleyArrayReadthrough]");
    use_counts[185] = 0;
    // Readthrough: hole in array, value on Object.prototype.
    CompileRun(c"var x = [,1]; Object.prototype[0] = 3; x[0];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[185]);
    rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kHoleyArrayReadthrough]");
    use_counts[185] = 0;
    // Readthrough: named property
    CompileRun(c"var x = []; Object.prototype.a = 3; x.a;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[185]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kHoleyArrayReadthrough]");
    use_counts[185] = 0;
    // No readthrough: not a JSArray.
    CompileRun(c"var x = {length: 1}; x.__proto__ = [4]; x[0];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[185]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kHoleyArrayReadthrough]");
    *global_use_counts.p() = std::ptr::null_mut::<i32>();
}

pub static register_test_HoleyArrayReadthrough: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HoleyArrayReadthrough() {
    CcTest::ctor(
        register_test_HoleyArrayReadthrough.p(),
        Some(TestHoleyArrayReadthrough),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"HoleyArrayReadthrough".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_HoleyArrayReadthrough.p());
}

pub unsafe fn TestArrayPrototypeHasElements() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let mut use_counts: [i32; Isolate::kUseCounterFeatureCount as usize] =
        [0; Isolate::kUseCounterFeatureCount as usize];
    *global_use_counts.p() = &raw mut use_counts as *mut i32;
    Isolate::SetUseCounterCallback(CcTest::isolate(), Some(MockUseCounterCallback));
    CompileRun(c"var a = []; a[1] = 2;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[83]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kArrayPrototypeHasElements]");
    CompileRun(c"var a = []; var p = []; a.__proto__ = p; p[1] = 2;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[83]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kArrayPrototypeHasElements]");
    CompileRun(c"Array.prototype[1] = 2;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[83]);
    rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kArrayPrototypeHasElements]");
    *global_use_counts.p() = std::ptr::null_mut::<i32>();
}

pub static register_test_ArrayPrototypeHasElements: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayPrototypeHasElements() {
    CcTest::ctor(
        register_test_ArrayPrototypeHasElements.p(),
        Some(TestArrayPrototypeHasElements),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"ArrayPrototypeHasElements".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ArrayPrototypeHasElements.p());
}

pub unsafe fn TestRegExpMatchAllUseCounters() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let mut use_counts: [i32; Isolate::kUseCounterFeatureCount as usize] =
        [0; Isolate::kUseCounterFeatureCount as usize];
    *global_use_counts.p() = &raw mut use_counts as *mut i32;
    Isolate::SetUseCounterCallback(CcTest::isolate(), Some(MockUseCounterCallback));
    // Normal RegExp matchAll: neither counter is triggered.
    CompileRun(c"/a/g[Symbol.matchAll]('a');".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[189]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpCustomSpecies]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[188]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]");
    // Object without custom species:
    CompileRun(
        c"const re0 = { flags: 'g', constructor: RegExp };RegExp.prototype[Symbol.matchAll].call(re0, 'a');".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[189]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpCustomSpecies]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[188]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]");
    // Custom species returning a global RegExp:
    CompileRun(c"function CustomSpecies(pattern, flags) { return new RegExp(pattern, flags); }const re1 = { flags: 'g', constructor: { [Symbol.species]: CustomSpecies } };RegExp.prototype[Symbol.matchAll].call(re1, 'a');".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[189]);
    rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kRegExpCustomSpecies]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[188]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]");
    // Custom species returning a non-global RegExp:
    CompileRun(c"function NonGlobalSpecies() { return /(?:)/; }const re2 = { flags: 'g', constructor: { [Symbol.species]: NonGlobalSpecies } };RegExp.prototype[Symbol.matchAll].call(re2, 'a');".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, use_counts[189]);
    rt::check!(_cmp, V8_Fatal, c"2 == use_counts[v8::Isolate::kRegExpCustomSpecies]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[188]);
    rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]");
    // Custom species returning global RegExp with mismatched unicode flag:
    CompileRun(c"function NonUnicodeSpecies() { return /a/g; }const re3 = { flags: 'gu', constructor: { [Symbol.species]: NonUnicodeSpecies } };RegExp.prototype[Symbol.matchAll].call(re3, 'a');".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(3, use_counts[189]);
    rt::check!(_cmp, V8_Fatal, c"3 == use_counts[v8::Isolate::kRegExpCustomSpecies]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, use_counts[188]);
    rt::check!(_cmp, V8_Fatal, c"2 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]");
    // Custom species returning global RegExp when receiver is non-global:
    CompileRun(c"function GlobalSpecies() { return /a/g; }const re4 = { flags: '', constructor: { [Symbol.species]: GlobalSpecies } };RegExp.prototype[Symbol.matchAll].call(re4, 'a');".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(4, use_counts[189]);
    rt::check!(_cmp, V8_Fatal, c"4 == use_counts[v8::Isolate::kRegExpCustomSpecies]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(3, use_counts[188]);
    rt::check!(_cmp, V8_Fatal, c"3 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]");
    *global_use_counts.p() = std::ptr::null_mut::<i32>();
}

pub static register_test_RegExpMatchAllUseCounters: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_RegExpMatchAllUseCounters() {
    CcTest::ctor(
        register_test_RegExpMatchAllUseCounters.p(),
        Some(TestRegExpMatchAllUseCounters),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"RegExpMatchAllUseCounters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_RegExpMatchAllUseCounters.p());
}

pub unsafe fn TestRegExpSplitUseCounters() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let mut use_counts: [i32; Isolate::kUseCounterFeatureCount as usize] =
        [0; Isolate::kUseCounterFeatureCount as usize];
    *global_use_counts.p() = &raw mut use_counts as *mut i32;
    Isolate::SetUseCounterCallback(CcTest::isolate(), Some(MockUseCounterCallback));
    // Normal RegExp split: neither counter is triggered.
    CompileRun(c"/a/[Symbol.split]('a-a');".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[189]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpCustomSpecies]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[188]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]");
    // Custom species returning a sticky RegExp:
    CompileRun(c"function CustomSpecies(pattern, flags) { return new RegExp(pattern, flags); }const re1 = { flags: '', constructor: { [Symbol.species]: CustomSpecies } };RegExp.prototype[Symbol.split].call(re1, 'a-a');".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[189]);
    rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kRegExpCustomSpecies]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[188]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]");
    // Custom species returning a non-sticky RegExp:
    CompileRun(c"function NonStickySpecies() { return /a/; }const re2 = { flags: '', constructor: { [Symbol.species]: NonStickySpecies } };RegExp.prototype[Symbol.split].call(re2, 'a-a');".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, use_counts[189]);
    rt::check!(_cmp, V8_Fatal, c"2 == use_counts[v8::Isolate::kRegExpCustomSpecies]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[188]);
    rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]");
    // Custom species returning sticky RegExp with mismatched unicode flag:
    CompileRun(c"function NonUnicodeSplitSpecies() { return /a/y; }const re3 = { flags: 'u', constructor: { [Symbol.species]: NonUnicodeSplitSpecies } };RegExp.prototype[Symbol.split].call(re3, 'a-a');".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(3, use_counts[189]);
    rt::check!(_cmp, V8_Fatal, c"3 == use_counts[v8::Isolate::kRegExpCustomSpecies]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, use_counts[188]);
    rt::check!(_cmp, V8_Fatal, c"2 == use_counts[v8::Isolate::kRegExpMatcherFlagsMismatch]");
    *global_use_counts.p() = std::ptr::null_mut::<i32>();
}

pub static register_test_RegExpSplitUseCounters: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_RegExpSplitUseCounters() {
    CcTest::ctor(
        register_test_RegExpSplitUseCounters.p(),
        Some(TestRegExpSplitUseCounters),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"RegExpSplitUseCounters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_RegExpSplitUseCounters.p());
}

pub unsafe fn TestBigInt() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let mut use_counts: [i32; Isolate::kUseCounterFeatureCount as usize] =
        [0; Isolate::kUseCounterFeatureCount as usize];
    *global_use_counts.p() = &raw mut use_counts as *mut i32;
    Isolate::SetUseCounterCallback(CcTest::isolate(), Some(MockUseCounterCallback));
    CompileRun(c"1 + 2; '123'; new Int32Array(1); new Float64Array(1);".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[191]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kBigInt]");
    CompileRun(c"123n;".as_ptr());
    let _cmp = CmpLTImpl_i32_i32(0, use_counts[191]);
    rt::check!(_cmp, V8_Fatal, c"0 < use_counts[v8::Isolate::kBigInt]");
    use_counts[191] = 0;
    CompileRun(c"function f() { return 456n; } f();".as_ptr());
    let _cmp = CmpLTImpl_i32_i32(0, use_counts[191]);
    rt::check!(_cmp, V8_Fatal, c"0 < use_counts[v8::Isolate::kBigInt]");
    use_counts[191] = 0;
    CompileRun(c"BigInt(123);".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[191]);
    rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kBigInt]");
    use_counts[191] = 0;
    CompileRun(c"BigInt('456');".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[191]);
    rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kBigInt]");
    use_counts[191] = 0;
    CompileRun(c"new BigInt64Array(1);".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[191]);
    rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kBigInt]");
    use_counts[191] = 0;
    CompileRun(c"new BigUint64Array(1);".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[191]);
    rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kBigInt]");
    use_counts[191] = 0;
    *global_use_counts.p() = std::ptr::null_mut::<i32>();
}

pub static register_test_BigInt: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BigInt() {
    CcTest::ctor(
        register_test_BigInt.p(),
        Some(TestBigInt),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"BigInt".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_BigInt.p());
}

pub unsafe fn TestExtendingNonExtensibleWithPrivate() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let mut use_counts: [i32; Isolate::kUseCounterFeatureCount as usize] =
        [0; Isolate::kUseCounterFeatureCount as usize];
    *global_use_counts.p() = &raw mut use_counts as *mut i32;
    Isolate::SetUseCounterCallback(CcTest::isolate(), Some(MockUseCounterCallback));
    // When flag is disabled, extending non-extensible objects with private fields
    // increments kExtendingNonExtensibleWithPrivate. Extending a proxy with an
    // isExtensible trap increments kExtendingNonExtensibleWithPrivateProxyTrap.
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).js_nonextensible_applies_to_private, false);
    CompileRun(c"class Base { constructor(o) { return o; } }\nclass SubField extends Base { #x = 1; constructor(o) { super(o); } }\nclass SubMethod extends Base {\n  #m() {}\n  constructor(o) { const fn = () => super(o); fn(); }\n}\nnew SubField({});\nnew SubMethod({});\n".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[157]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[192]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]");
    CompileRun(c"new SubField(Object.preventExtensions({}));\n".as_ptr());
    let _cmp = CmpGTImpl_i32_i32(use_counts[157], 0);
    rt::check!(_cmp, V8_Fatal, c"use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate] > 0");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[192]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]");
    use_counts[157] = 0;
    CompileRun(c"new SubField(new Proxy({}, {}));\n".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[157]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[192]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]");
    CompileRun(c"new SubField(new Proxy({}, { isExtensible() { return true; } }));\n".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[157]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]");
    let _cmp = CmpGTImpl_i32_i32(use_counts[192], 0);
    rt::check!(_cmp, V8_Fatal, c"use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap] > 0");
    use_counts[192] = 0;
    // Handler with an accessor must not trigger the accessor getter.
    CompileRun(c"new SubField(new Proxy({}, { get isExtensible() { throw new Error(); } }));\n".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[157]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[192]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]");
    CompileRun(c"new SubMethod(Object.preventExtensions({}));\n".as_ptr());
    let _cmp = CmpGTImpl_i32_i32(use_counts[157], 0);
    rt::check!(_cmp, V8_Fatal, c"use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate] > 0");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[192]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]");
    use_counts[157] = 0;
    CompileRun(c"new SubMethod(new Proxy({}, {}));\n".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[157]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[192]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]");
    CompileRun(c"new SubMethod(new Proxy({}, { isExtensible() { return true; } }));\n".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[157]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]");
    let _cmp = CmpGTImpl_i32_i32(use_counts[192], 0);
    rt::check!(_cmp, V8_Fatal, c"use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap] > 0");
    use_counts[192] = 0;
    // When flag is enabled, attempting to extend non-extensible objects with
    // private fields also increments kExtendingNonExtensibleWithPrivate, and
    // proxies with an isExtensible trap increment
    // kExtendingNonExtensibleWithPrivateProxyTrap.
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).js_nonextensible_applies_to_private, true);
    CompileRun(c"class Base2 { constructor(o) { return o; } }\nclass SubField2 extends Base2 { #x = 1; constructor(o) { super(o); } }\nclass SubMethod2 extends Base2 {\n  #m() {}\n  constructor(o) { const fn = () => super(o); fn(); }\n}\n".as_ptr());
    CompileRun(c"try { new SubField2(Object.preventExtensions({})); } catch (e) {}\n".as_ptr());
    let _cmp = CmpGTImpl_i32_i32(use_counts[157], 0);
    rt::check!(_cmp, V8_Fatal, c"use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate] > 0");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[192]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]");
    use_counts[157] = 0;
    CompileRun(c"try { new SubField2(new Proxy({}, {})); } catch (e) {}\n".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[157]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[192]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]");
    CompileRun(c"try { new SubField2(new Proxy({}, { isExtensible() { return true; } })); } catch (e) {}\n".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[157]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]");
    let _cmp = CmpGTImpl_i32_i32(use_counts[192], 0);
    rt::check!(_cmp, V8_Fatal, c"use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap] > 0");
    use_counts[192] = 0;
    CompileRun(c"try { new SubMethod2(Object.preventExtensions({})); } catch (e) {}\n".as_ptr());
    let _cmp = CmpGTImpl_i32_i32(use_counts[157], 0);
    rt::check!(_cmp, V8_Fatal, c"use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate] > 0");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[192]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]");
    use_counts[157] = 0;
    CompileRun(c"try { new SubMethod2(new Proxy({}, {})); } catch (e) {}\n".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[157]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[192]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap]");
    CompileRun(c"try { new SubMethod2(new Proxy({}, { isExtensible() { return true; } })); } catch (e) {}\n".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[157]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivate]");
    let _cmp = CmpGTImpl_i32_i32(use_counts[192], 0);
    rt::check!(_cmp, V8_Fatal, c"use_counts[v8::Isolate::kExtendingNonExtensibleWithPrivateProxyTrap] > 0");
    use_counts[192] = 0;
    *global_use_counts.p() = std::ptr::null_mut::<i32>();
}

pub static register_test_ExtendingNonExtensibleWithPrivate: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ExtendingNonExtensibleWithPrivate() {
    CcTest::ctor(
        register_test_ExtendingNonExtensibleWithPrivate.p(),
        Some(TestExtendingNonExtensibleWithPrivate),
        c"../../test/cctest/test-usecounters.cc".as_ptr(),
        c"ExtendingNonExtensibleWithPrivate".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ExtendingNonExtensibleWithPrivate.p());
}
