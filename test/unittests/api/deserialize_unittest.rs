// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/deserialize-unittest.cc

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::{CachedData, ConsumeCodeCacheTask};
use crate::include::v8_value::Value;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::execution::isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::casting::{cast, is};
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestInfo};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::lib::format::{BasicFormatStringI8, format};
#[cfg(feature = "tests")]
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string;
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    UniquePtrDeserializeTestDeserializeKeepsApiSourceMapURLTest,
    UniquePtrDeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest,
    UniquePtrDeserializeTestDeserializeLongMagicCommentsTest,
    UniquePtrDeserializeTestDeserializeRejectsDifferentSourceTest, UniquePtrDeserializeTestDeserializeTest,
    UniquePtrDeserializeTestOffThreadDeserializeLongMagicCommentsTest,
    UniquePtrDeserializeTestOffThreadDeserializeRejectsDifferentSourceTest,
    UniquePtrDeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest,
    UniquePtrDeserializeTestOffThreadDeserializeTest,
    UniquePtrMergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest,
    UniquePtrMergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest,
    UniquePtrMergeDeserializedCodeTestMainThreadReMergeTest, UniquePtrMergeDeserializedCodeTestMergeBasicTest,
    UniquePtrMergeDeserializedCodeTestMergeBasicWithFlushingTest,
    UniquePtrMergeDeserializedCodeTestMergeBasicWithLateFlushingTest,
    UniquePtrMergeDeserializedCodeTestMergeIntoFlushedSFIsTest,
    UniquePtrMergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest,
    UniquePtrMergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest,
    UniquePtrMergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest,
    UniquePtrMergeDeserializedCodeTestMergeWithNoFollowUpWorkTest,
    UniquePtrMergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest,
    UniquePtrMergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest,
    UniquePtrMergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest,
    UniquePtrMergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest,
    UniquePtrMergeDeserializedCodeTestRegress1360024Test,
    UniquePtrMergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest,
};
#[cfg(feature = "unittests")]
use crate::lib::vector::{
    VectorCachedData, VectorConsumeCodeCacheTask, VectorDeserializeThread, VectorFunction, VectorMergeThread,
};
#[cfg(feature = "unittests")]
use crate::src::base::logging::{cmp_eq_impl_local, cmp_eq_impl_maybe_object};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::memory::{
    make_unique_cached_data, make_unique_deserialize_thread, make_unique_merge_thread,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_deserialize_test, get_type_id_merge_deserialized_code_test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, invoke_major_gc};
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::{CountersMode, IsolateWrapper, TestWithPlatform};
#[cfg(not(feature = "libv8.so"))]
use crate::imports::strcmp;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_context::Context;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_function::Function;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate::IsolateScope;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::{HandleScope, MaybeLocal};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_primitive::{Integer, NewStringType, String, Utf8Value, undefined};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_script::{BufferPolicy, NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource, UnboundScript};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::format::basic_format_string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, make_unique};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::{add_str, add_string, add_string_string};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::eq;
#[cfg(not(feature = "libv8.so"))]
use crate::src::api::api::Utils;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{check_4, check_eq, check_eq_3, check_eq_5, check_not_null, check_null, v8_fatal};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::one_byte_vector_with_length;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::{AllocationHint, AllocationType};
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::base::logging::cmp_eq_impl_lhs_maybe_object;
#[cfg(not(feature = "libv8.so"))]
use crate::src::flags::flags::V8_FLAGS;
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::{Handle_2, handle};
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::heap_layout::HeapLayout;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::script;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::bytecode_array::BytecodeArray;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::casting::{CastTraitsImpl, try_cast_tagged_union};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, WeakFixedArray};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_object::{HeapObject, is_seq_one_byte_string, is_seq_string, is_sliced_string, is_string};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_function::JSFunction;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::objects::{CastTraitsBytecodeArray, CastTraitsSharedFunctionInfo, Object};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::oddball::Undefined;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::string::{EqualityType, SlicedString};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, make_weak, make_weak_or_smi};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::trusted_object::TrustedObject;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::Union;
#[cfg(not(feature = "libv8.so"))]
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(not(feature = "libv8.so"))]
use crate::src::sandbox::isolate::IsolateForSandbox;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::common::flag_utils::FlagScope;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSetupShouldBeSpelledSetUp;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::libc__::src::src::string::to_string;
#[cfg(not(feature = "libv8.so"))]
use std::marker::PhantomData;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest {
    pub base: TestWithPlatform,
    pub isolate: Ptr<Isolate>,
    pub context: Global<Context>,
}

#[cfg(feature = "unittests")]
rt::derives!(DeserializeTest, base: TestWithPlatform);

#[cfg(feature = "unittests")]
impl DeserializeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DESERIALIZE_TEST_VTABLE));
        self.m().isolate = Ptr::null();
        self.m().context = Global::<Context>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DESERIALIZE_TEST_VTABLE));
        self.context.destroy();
        TestWithPlatform::destroy(self);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateAndContextScope {
    pub test: Ptr<DeserializeTest>,
    pub isolate_wrapper: IsolateWrapper,
    pub isolate_scope: IsolateScope,
    pub handle_scope: HandleScope,
}

#[cfg(feature = "unittests")]
impl IsolateAndContextScope {
    #[inline]
    pub unsafe fn construct(&self, test: Ptr<DeserializeTest>) {
        self.m().test = test;
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
        self.m().isolate_scope = IsolateScope::new(self.isolate_wrapper.isolate());
        self.m().handle_scope = HandleScope::new(self.isolate_wrapper.isolate());
        check_null!(test.isolate, c"(test->isolate_) == nullptr");
        check!(test.context.is_empty(), c"test->context_.IsEmpty()");
        test.m().isolate = self.isolate_wrapper.isolate();
        let context = Context::make(
            test.isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        test.context.reset_with_isolate(test.isolate, context.p());
        context.enter();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.test.context.get(self.test.isolate).exit();
        self.test.m().isolate = Ptr::null();
        self.test.context.reset();
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        self.isolate_wrapper.destroy();
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for IsolateAndContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateAndContextScope) { IsolateAndContextScope::destroy(&*this) }
}

#[cfg(feature = "unittests")]
impl DeserializeTest {
    #[inline]
    pub unsafe fn new_string(&self, val: Ptr<i8>) -> Local<String> {
        Ptr::to(&mut String::new_from_utf8(self.isolate(), val, NewStringType::Normal, -1)).to_local_checked()
    }

    #[inline]
    pub unsafe fn run_global_func(&self, name: Ptr<i8>) -> Local<Value> {
        let func_val =
            Ptr::to(&mut self.context().global().get(self.context(), Local::from_local(self.new_string(name))))
                .to_local_checked();
        check!(func_val.is_function(), c"func_val->IsFunction()");
        let func = Local::<Function>::cast(func_val);
        Ptr::to(&mut func.call(self.context(), Local::from_local_primitive(undefined(self.isolate())), 0, Ptr::null()))
            .to_local_checked()
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    // DCHECK(!context.is_empty());
    pub unsafe fn context(&self) -> Local<Context> { self.context.get(self.isolate) }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTest),
    pub delete: unsafe fn(*mut DeserializeTest),
    pub set_up: unsafe fn(*mut DeserializeTest),
    pub tear_down: unsafe fn(*mut DeserializeTest),
    pub test_body: unsafe fn(*mut DeserializeTest),
    pub setup: unsafe fn(*mut DeserializeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_VTABLE: rt::Const<(rt::VTable<DeserializeTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeserializeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Check that deserialization works.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(DeserializeTestDeserializeTest, base: DeserializeTest);

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        {
            rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
            let source_code = self.new_string(c"function foo() { return 42; }".p());
            let script = Ptr::to(&mut Script::compile(self.context(), source_code, Ptr::null())).to_local_checked();
            check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
            let _cmp = cmp_eq_impl_local(
                Ptr::to(&mut self.run_global_func(c"foo".p())),
                Ptr::to(&mut Integer::make(self.isolate(), 42)),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
            cached_data.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache(script.get_unbound_script()));
        }
        rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
        let source_code = self.new_string(c"function foo() { return 42; }".p());
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::new(source_code, cached_data.release(), Ptr::null())
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.context(),
            source.p(),
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(!source.get_cached_data().rejected, c"!source.GetCachedData()->rejected");
        check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
        let _cmp = cmp_eq_impl_local(
            Ptr::to(&mut self.run_global_func(c"foo".p())),
            Ptr::to(&mut Integer::make(self.isolate(), 42)),
        );
        rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == v8::Integer::New(isolate(), 42)");
    }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeserializeTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Deserialize".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/deserialize-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    84,
                ))
                .0,
            ),
            get_type_id_deserialize_test(),
            SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".p(),
                84,
            ),
            SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".p(),
                84,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeserializeTestDeserializeTest>(
                    TestFactoryImpl::<DeserializeTestDeserializeTest>::new_deserialize_test_deserialize_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeserializeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DESERIALIZE_TEST_DESERIALIZE_TEST_VTABLE));
        // Check that deserialization works.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeserializeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestDeserializeTest),
    pub delete: unsafe fn(*mut DeserializeTestDeserializeTest),
    pub set_up: unsafe fn(*mut DeserializeTestDeserializeTest),
    pub tear_down: unsafe fn(*mut DeserializeTestDeserializeTest),
    pub test_body: unsafe fn(*mut DeserializeTestDeserializeTest),
    pub setup: unsafe fn(*mut DeserializeTestDeserializeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_TEST_VTABLE: rt::Const<(rt::VTable<DeserializeTestDeserializeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeserializeTestDeserializeTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

/// Check that deserialization with a different script rejects the cache but
/// still works via standard compilation.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeRejectsDifferentSourceTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(DeserializeTestDeserializeRejectsDifferentSourceTest, base: DeserializeTest);

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeRejectsDifferentSourceTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        {
            rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
            let source_code = self.new_string(c"function foo() { return 42; }".p());
            let script = Ptr::to(&mut Script::compile(self.context(), source_code, Ptr::null())).to_local_checked();
            check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
            let _cmp = cmp_eq_impl_local(
                Ptr::to(&mut self.run_global_func(c"foo".p())),
                Ptr::to(&mut Integer::make(self.isolate(), 42)),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
            cached_data.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache(script.get_unbound_script()));
        }
        rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
        // The source hash is based on the source length, so have to make sure that
        // this is different here.
        let source_code = self.new_string(c"function bar() { return 142; }".p());
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::new(source_code, cached_data.release(), Ptr::null())
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.context(),
            source.p(),
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(source.get_cached_data().rejected, c"source.GetCachedData()->rejected");
        check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
        let _cmp = cmp_eq_impl_local(
            Ptr::to(&mut self.run_global_func(c"bar".p())),
            Ptr::to(&mut Integer::make(self.isolate(), 142)),
        );
        rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"bar\") == v8::Integer::New(isolate(), 142)");
    }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_REJECTS_DIFFERENT_SOURCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_deserialize_test_deserialize_rejects_different_source_test_test_info() {
    *DESERIALIZE_TEST_DESERIALIZE_REJECTS_DIFFERENT_SOURCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeserializeTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeserializeRejectsDifferentSource".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 119)).0), get_type_id_deserialize_test(), SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 119), SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 119), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeserializeTestDeserializeRejectsDifferentSourceTest>(TestFactoryImpl::<DeserializeTestDeserializeRejectsDifferentSourceTest>::new_deserialize_test_deserialize_rejects_different_source_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeRejectsDifferentSourceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeserializeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DESERIALIZE_TEST_DESERIALIZE_REJECTS_DIFFERENT_SOURCE_TEST_VTABLE));
        // Check that deserialization with a different script rejects the cache but
        // still works via standard compilation.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeserializeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeRejectsDifferentSourceTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestDeserializeRejectsDifferentSourceTest),
    pub delete: unsafe fn(*mut DeserializeTestDeserializeRejectsDifferentSourceTest),
    pub set_up: unsafe fn(*mut DeserializeTestDeserializeRejectsDifferentSourceTest),
    pub tear_down: unsafe fn(*mut DeserializeTestDeserializeRejectsDifferentSourceTest),
    pub test_body: unsafe fn(*mut DeserializeTestDeserializeRejectsDifferentSourceTest),
    pub setup:
        unsafe fn(*mut DeserializeTestDeserializeRejectsDifferentSourceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_REJECTS_DIFFERENT_SOURCE_TEST_VTABLE: rt::Const<(
    rt::VTable<DeserializeTestDeserializeRejectsDifferentSourceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeserializeTestDeserializeRejectsDifferentSourceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeThread {
    pub base: Thread,
    pub task: unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>,
}

rt::derives!(DeserializeThread, base: Thread);

impl DeserializeThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DeserializeThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DESERIALIZE_THREAD_VTABLE));
        self.task.destroy::<(), (), (), ()>();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, task: Ptr<ConsumeCodeCacheTask>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"DeserializeThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(DESERIALIZE_THREAD_VTABLE));
        self.m().task = unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::with_ptr(task);
    }

    #[inline]
    pub unsafe fn run(&self) { self.task.run(); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn take_task(&self) -> unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>> {
        unique_ptr::new_move(self.task.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeThreadVtable {
    pub destroy: unsafe fn(*mut DeserializeThread),
    pub delete: unsafe fn(*mut DeserializeThread),
    pub run: unsafe fn(*mut DeserializeThread),
    pub notify_started_and_dispatch: unsafe fn(*mut DeserializeThread),
    pub dispatch: unsafe fn(*mut DeserializeThread),
}

impl rt::Destroy for DeserializeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeserializeThread) { DeserializeThread::destroy(&*this) }
}

pub static DESERIALIZE_THREAD_VTABLE: rt::Const<(rt::VTable<DeserializeThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeserializeThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

/// Check that off-thread deserialization works.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestOffThreadDeserializeTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(DeserializeTestOffThreadDeserializeTest, base: DeserializeTest);

#[cfg(feature = "unittests")]
impl DeserializeTestOffThreadDeserializeTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        {
            rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
            let source_code = self.new_string(c"function foo() { return 42; }".p());
            let script = Ptr::to(&mut Script::compile(self.context(), source_code, Ptr::null())).to_local_checked();
            check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
            let _cmp = cmp_eq_impl_local(
                Ptr::to(&mut self.run_global_func(c"foo".p())),
                Ptr::to(&mut Integer::make(self.isolate(), 42)),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
            cached_data.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache(script.get_unbound_script()));
        }
        rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
        rt::object!(
            deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                self.isolate(),
                make_unique_cached_data(cached_data.data, cached_data.length, BufferPolicy::BufferNotOwned)
            ))
        );
        check!(deserialize_thread.start(), c"deserialize_thread.Start()");
        deserialize_thread.join();
        let source_code = self.new_string(c"function foo() { return 42; }".p());
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::new(
                source_code,
                cached_data.release(),
                Ptr::to(&mut rt::scoped(deserialize_thread.take_task()).0).release()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.context(),
            source.p(),
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(!source.get_cached_data().rejected, c"!source.GetCachedData()->rejected");
        check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
        let _cmp = cmp_eq_impl_local(
            Ptr::to(&mut self.run_global_func(c"foo".p())),
            Ptr::to(&mut Integer::make(self.isolate(), 42)),
        );
        rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == v8::Integer::New(isolate(), 42)");
    }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_deserialize_test_off_thread_deserialize_test_test_info() {
    *DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeserializeTest".p(), rt::zeroed!(allocator<i8>))).0), c"OffThreadDeserialize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 170)).0), get_type_id_deserialize_test(), SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 170), SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 170), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeserializeTestOffThreadDeserializeTest>(TestFactoryImpl::<DeserializeTestOffThreadDeserializeTest>::new_deserialize_test_off_thread_deserialize_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestOffThreadDeserializeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeserializeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_TEST_VTABLE));
        // Check that off-thread deserialization works.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeserializeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestOffThreadDeserializeTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestOffThreadDeserializeTest),
    pub delete: unsafe fn(*mut DeserializeTestOffThreadDeserializeTest),
    pub set_up: unsafe fn(*mut DeserializeTestOffThreadDeserializeTest),
    pub tear_down: unsafe fn(*mut DeserializeTestOffThreadDeserializeTest),
    pub test_body: unsafe fn(*mut DeserializeTestOffThreadDeserializeTest),
    pub setup: unsafe fn(*mut DeserializeTestOffThreadDeserializeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<DeserializeTestOffThreadDeserializeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeserializeTestOffThreadDeserializeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
pub unsafe fn long_magic_comment_value(ret: Ptr<string>) {
    format(
        ret,
        BasicFormatStringI8 { __str: string_view::of(c"data:application/json;base64,{:A>2000}") },
        Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn source_with_long_magic_comments(ret: Ptr<string>, mut body: string_view) {
    let a = basic_format_string::<Ptr<string_view>, string> {
        __str: string_view::of(c"{0}\n//# sourceURL={1}\n//# sourceMappingURL={1}\n//# debugId={1}\n"),
        _of: PhantomData,
    };
    rt::object!(string, t = long_magic_comment_value());
    crate::lib::format::format(ret, a, body.p(), t);
}

/// Compiled scripts have the source map URL magic comment value as a slice of
/// the source (the source URL and debug ID are sequential copies). The code
/// cache contains it as a sequential string, since the slice could not be
/// deserialized off-thread, where the source is not available.
#[cfg(feature = "unittests")]
pub unsafe fn check_long_magic_comment_values(isolate: Ptr<Isolate>, script: Local<Script>, expect_slices: bool) {
    let i_isolate = isolate.cast::<isolate::Isolate>();
    let i_script = <DirectHandle<script::Script>>::with_object(
        cast::<script::Script, HeapObject, _, Tagged<script::Script>>(
            Utils::open_direct_handle_unbound_script(script.get_unbound_script().deref()).script(),
        ),
        i_isolate,
    );
    rt::object!(string, value = long_magic_comment_value());
    // The source URL and debug ID are always sequential strings.
    let mut copied_fields: [TaggedObject; 2] = [
        TaggedObject::from_tagged_impl(i_script.source_url().base.base),
        TaggedObject::from_tagged_impl(i_script.debug_id().base.base),
    ];
    for field in rt::values_in(copied_fields.p()) {
        check!(is_seq_string(field), c"i::IsSeqString(field)");
        check!(
            cast::<crate::src::objects::string::String, Object, _, Tagged<crate::src::objects::string::String>>(field)
                .is_equal_to::<{ EqualityType::WholeString as i32 }, _>(one_byte_vector_with_length(
                    value.data_mut(),
                    value.size()
                )),
            c"i::Cast<i::String>(field)->IsEqualTo( base::OneByteVector(value.data(), value.size()))"
        );
    }
    let source_mapping_url = i_script.source_mapping_url();
    check_eq!(
        expect_slices,
        is_sliced_string(source_mapping_url),
        c"expect_slices == i::IsSlicedString(source_mapping_url)"
    );
    if expect_slices {
        let _cmp = cmp_eq_impl_string(
            cast::<SlicedString, Object, _, Tagged<SlicedString>>(source_mapping_url).parent(),
            i_script.source(),
        );
        rt::check!(_cmp, v8_fatal, c"i::Cast<i::SlicedString>(source_mapping_url)->parent() == i_script->source()");
    }
    check!(
        cast::<crate::src::objects::string::String, Object, _, Tagged<crate::src::objects::string::String>>(
            source_mapping_url
        )
        .is_equal_to::<{ EqualityType::WholeString as i32 }, _>(one_byte_vector_with_length(
            value.data_mut(),
            value.size()
        )),
        c"i::Cast<i::String>(source_mapping_url) ->IsEqualTo(base::OneByteVector(value.data(), value.size()))"
    );
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeLongMagicCommentsTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(DeserializeTestDeserializeLongMagicCommentsTest, base: DeserializeTest);

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeLongMagicCommentsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(
            string,
            source_text = source_with_long_magic_comments(string_view::of(c"function foo() { return 42; }"))
        );
        {
            rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
            let script =
                Ptr::to(&mut Script::compile(self.context(), self.new_string(source_text.c_str()), Ptr::null()))
                    .to_local_checked();
            check_long_magic_comment_values(self.isolate(), script, true);
            cached_data.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache(script.get_unbound_script()));
        }
        rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
        rt::scoped!(
            ScriptCompilerSource,
            source =
                ScriptCompilerSource::new(self.new_string(source_text.c_str()), cached_data.release(), Ptr::null())
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.context(),
            source.p(),
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(!source.get_cached_data().rejected, c"!source.GetCachedData()->rejected");
        check_long_magic_comment_values(self.isolate(), script, false);
        check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
        let _cmp = cmp_eq_impl_local(
            Ptr::to(&mut self.run_global_func(c"foo".p())),
            Ptr::to(&mut Integer::make(self.isolate(), 42)),
        );
        rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
    }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_LONG_MAGIC_COMMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_deserialize_test_deserialize_long_magic_comments_test_test_info() {
    *DESERIALIZE_TEST_DESERIALIZE_LONG_MAGIC_COMMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeserializeTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeserializeLongMagicComments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 257)).0), get_type_id_deserialize_test(), SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 257), SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 257), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeserializeTestDeserializeLongMagicCommentsTest>(TestFactoryImpl::<DeserializeTestDeserializeLongMagicCommentsTest>::new_deserialize_test_deserialize_long_magic_comments_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeLongMagicCommentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeserializeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DESERIALIZE_TEST_DESERIALIZE_LONG_MAGIC_COMMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeserializeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeLongMagicCommentsTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsTest),
    pub delete: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsTest),
    pub set_up: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsTest),
    pub tear_down: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsTest),
    pub test_body: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsTest),
    pub setup: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_LONG_MAGIC_COMMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeserializeTestDeserializeLongMagicCommentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeserializeTestDeserializeLongMagicCommentsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestOffThreadDeserializeLongMagicCommentsTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(DeserializeTestOffThreadDeserializeLongMagicCommentsTest, base: DeserializeTest);

#[cfg(feature = "unittests")]
impl DeserializeTestOffThreadDeserializeLongMagicCommentsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(
            string,
            source_text = source_with_long_magic_comments(string_view::of(c"function foo() { return 42; }"))
        );
        {
            rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
            let script =
                Ptr::to(&mut Script::compile(self.context(), self.new_string(source_text.c_str()), Ptr::null()))
                    .to_local_checked();
            check_long_magic_comment_values(self.isolate(), script, true);
            cached_data.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache(script.get_unbound_script()));
        }
        rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
        rt::object!(
            deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                self.isolate(),
                make_unique_cached_data(cached_data.data, cached_data.length, BufferPolicy::BufferNotOwned)
            ))
        );
        check!(deserialize_thread.start(), c"deserialize_thread.Start()");
        deserialize_thread.join();
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::new(
                self.new_string(source_text.c_str()),
                cached_data.release(),
                Ptr::to(&mut rt::scoped(deserialize_thread.take_task()).0).release()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.context(),
            source.p(),
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(!source.get_cached_data().rejected, c"!source.GetCachedData()->rejected");
        check_long_magic_comment_values(self.isolate(), script, false);
        check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
        let _cmp = cmp_eq_impl_local(
            Ptr::to(&mut self.run_global_func(c"foo".p())),
            Ptr::to(&mut Integer::make(self.isolate(), 42)),
        );
        rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
    }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_LONG_MAGIC_COMMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_deserialize_test_off_thread_deserialize_long_magic_comments_test_test_info() {
    *DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_LONG_MAGIC_COMMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeserializeTest".p(), rt::zeroed!(allocator<i8>))).0), c"OffThreadDeserializeLongMagicComments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 286)).0), get_type_id_deserialize_test(), SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 286), SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 286), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeserializeTestOffThreadDeserializeLongMagicCommentsTest>(TestFactoryImpl::<DeserializeTestOffThreadDeserializeLongMagicCommentsTest>::new_deserialize_test_off_thread_deserialize_long_magic_comments_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestOffThreadDeserializeLongMagicCommentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeserializeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_LONG_MAGIC_COMMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeserializeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestOffThreadDeserializeLongMagicCommentsTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestOffThreadDeserializeLongMagicCommentsTest),
    pub delete: unsafe fn(*mut DeserializeTestOffThreadDeserializeLongMagicCommentsTest),
    pub set_up: unsafe fn(*mut DeserializeTestOffThreadDeserializeLongMagicCommentsTest),
    pub tear_down: unsafe fn(*mut DeserializeTestOffThreadDeserializeLongMagicCommentsTest),
    pub test_body: unsafe fn(*mut DeserializeTestOffThreadDeserializeLongMagicCommentsTest),
    pub setup:
        unsafe fn(*mut DeserializeTestOffThreadDeserializeLongMagicCommentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_LONG_MAGIC_COMMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeserializeTestOffThreadDeserializeLongMagicCommentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeserializeTestOffThreadDeserializeLongMagicCommentsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest, base: DeserializeTest);

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest {
    pub unsafe fn test_body(&self) {
        // The source is two-byte, but the magic comment values are one-byte. The
        // values are two-byte slices of the source, but should be cached (and
        // deserialized) as one-byte strings.
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(
            string,
            source_text =
                source_with_long_magic_comments(string_view::of(c"var s = 'א';\nfunction foo() { return 42; }"))
        );
        {
            rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
            let script =
                Ptr::to(&mut Script::compile(self.context(), self.new_string(source_text.c_str()), Ptr::null()))
                    .to_local_checked();
            check_long_magic_comment_values(self.isolate(), script, true);
            let i_script = <DirectHandle<script::Script>>::with_object(
                cast::<script::Script, HeapObject, _, Tagged<script::Script>>(
                    Utils::open_direct_handle_unbound_script(script.get_unbound_script().deref()).script(),
                ),
                self.isolate().cast(),
            );
            check!(
                cast::<
                    crate::src::objects::string::String,
                    Union<crate::src::objects::string::String, Undefined>,
                    _,
                    Tagged<crate::src::objects::string::String>,
                >(i_script.source())
                .is_two_byte_representation(),
                c"i::Cast<i::String>(i_script->source())->IsTwoByteRepresentation()"
            );
            cached_data.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache(script.get_unbound_script()));
        }
        let mut t = rt::room!([bool; 2]);
        *t.p().cast::<bool>().m() = false;
        *t.p().cast::<bool>().add(1).m() = true;
        let range = initializer_list::<bool>::of(t.p().raw());
        for off_thread in rt::values(range.begin(), range.end()) {
            rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
            rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, data = make_unique_cached_data(cached_data.data, cached_data.length, BufferPolicy::BufferNotOwned));
            rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::new());
            if off_thread {
                rt::object!(
                    deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                        self.isolate(),
                        make_unique_cached_data(cached_data.data, cached_data.length, BufferPolicy::BufferNotOwned)
                    ))
                );
                check!(deserialize_thread.start(), c"deserialize_thread.Start()");
                deserialize_thread.join();
                task.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(deserialize_thread.take_task()).0));
            }
            rt::scoped!(
                ScriptCompilerSource,
                source =
                    ScriptCompilerSource::new(self.new_string(source_text.c_str()), data.release(), task.release())
            );
            let script = Ptr::to(&mut ScriptCompiler::compile(
                self.context(),
                source.p(),
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check!(!source.get_cached_data().rejected, c"!source.GetCachedData()->rejected");
            check_long_magic_comment_values(self.isolate(), script, false);
            let i_script = <DirectHandle<script::Script>>::with_object(
                cast::<script::Script, HeapObject, _, Tagged<script::Script>>(
                    Utils::open_direct_handle_unbound_script(script.get_unbound_script().deref()).script(),
                ),
                self.isolate().cast(),
            );
            let mut fields: [TaggedObject; 3] = [
                TaggedObject::from_tagged_impl(i_script.source_url().base.base),
                i_script.source_mapping_url(),
                TaggedObject::from_tagged_impl(i_script.debug_id().base.base),
            ];
            for field in rt::values_in(fields.p()) {
                check!(is_seq_one_byte_string(field), c"i::IsSeqOneByteString(field)");
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_LONG_MAGIC_COMMENTS_FROM_TWO_BYTE_SOURCE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_deserialize_test_deserialize_long_magic_comments_from_two_byte_source_test_test_info() {
    *DESERIALIZE_TEST_DESERIALIZE_LONG_MAGIC_COMMENTS_FROM_TWO_BYTE_SOURCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeserializeTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeserializeLongMagicCommentsFromTwoByteSource".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 324)).0), get_type_id_deserialize_test(), SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 324), SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 324), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest>(TestFactoryImpl::<DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest>::new_deserialize_test_deserialize_long_magic_comments_from_two_byte_source_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeserializeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DESERIALIZE_TEST_DESERIALIZE_LONG_MAGIC_COMMENTS_FROM_TWO_BYTE_SOURCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeserializeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest),
    pub delete: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest),
    pub set_up: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest),
    pub tear_down: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest),
    pub test_body: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest),
    pub setup: unsafe fn(
        *mut DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_LONG_MAGIC_COMMENTS_FROM_TWO_BYTE_SOURCE_TEST_VTABLE: rt::Const<(
    rt::VTable<DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeKeepsApiSourceMapURLTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(DeserializeTestDeserializeKeepsApiSourceMapURLTest, base: DeserializeTest);

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeKeepsApiSourceMapURLTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(
            string,
            source_text = source_with_long_magic_comments(string_view::of(c"function foo() { return 42; }"))
        );
        let compile = move |data: Ptr<CachedData>| -> Local<Script> {
            rt::local!(
                origin = ScriptOrigin::construct(
                    Local::from_local(self.new_string(c"origin.js".p())),
                    0,
                    0,
                    false,
                    -1,
                    Local::from_local(self.new_string(c"api.js.map".p())),
                    false,
                    false,
                    false,
                    Local::new()
                )
            );
            rt::scoped!(
                ScriptCompilerSource,
                source =
                    ScriptCompilerSource::with_origin(self.new_string(source_text.c_str()), origin, data, Ptr::null())
            );
            let script = Ptr::to(&mut ScriptCompiler::compile(
                self.context(),
                source.p(),
                if !data.is_null() { ScriptCompiler::CONSUME_CODE_CACHE } else { ScriptCompiler::NO_COMPILE_OPTIONS },
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check!(data.is_null() || !source.get_cached_data().rejected, c"!data || !source.GetCachedData()->rejected");
            rt::object!(
                url = Utf8Value::construct(self.isolate(), script.get_unbound_script().get_source_mapping_url())
            );
            check_eq!(
                0,
                strcmp(c"api.js.map".as_ptr(), (*url).deref_mut().raw()),
                c"0 == strcmp(\"api.js.map\", *url)"
            );
            script
        };
        {
            rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
            let script: Local<Script> = compile(Ptr::null());
            cached_data.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache(script.get_unbound_script()));
        }
        rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
        compile(cached_data.release());
    }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_KEEPS_API_SOURCE_MAP_URL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_deserialize_test_deserialize_keeps_api_source_map_url_test_test_info() {
    *DESERIALIZE_TEST_DESERIALIZE_KEEPS_API_SOURCE_MAP_URL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeserializeTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeserializeKeepsApiSourceMapURL".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 384)).0), get_type_id_deserialize_test(), SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 384), SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 384), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeserializeTestDeserializeKeepsApiSourceMapURLTest>(TestFactoryImpl::<DeserializeTestDeserializeKeepsApiSourceMapURLTest>::new_deserialize_test_deserialize_keeps_api_source_map_url_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeKeepsApiSourceMapURLTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeserializeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DESERIALIZE_TEST_DESERIALIZE_KEEPS_API_SOURCE_MAP_URL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeserializeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeKeepsApiSourceMapURLTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestDeserializeKeepsApiSourceMapURLTest),
    pub delete: unsafe fn(*mut DeserializeTestDeserializeKeepsApiSourceMapURLTest),
    pub set_up: unsafe fn(*mut DeserializeTestDeserializeKeepsApiSourceMapURLTest),
    pub tear_down: unsafe fn(*mut DeserializeTestDeserializeKeepsApiSourceMapURLTest),
    pub test_body: unsafe fn(*mut DeserializeTestDeserializeKeepsApiSourceMapURLTest),
    pub setup: unsafe fn(*mut DeserializeTestDeserializeKeepsApiSourceMapURLTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_KEEPS_API_SOURCE_MAP_URL_TEST_VTABLE: rt::Const<(
    rt::VTable<DeserializeTestDeserializeKeepsApiSourceMapURLTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeserializeTestDeserializeKeepsApiSourceMapURLTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Check that off-thread deserialization works.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest, base: DeserializeTest);

#[cfg(feature = "unittests")]
impl DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        {
            rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
            let source_code = self.new_string(c"function foo() { return 42; }".p());
            let script = Ptr::to(&mut Script::compile(self.context(), source_code, Ptr::null())).to_local_checked();
            check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
            let _cmp = cmp_eq_impl_local(
                Ptr::to(&mut self.run_global_func(c"foo".p())),
                Ptr::to(&mut Integer::make(self.isolate(), 42)),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
            cached_data.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache(script.get_unbound_script()));
        }
        rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
        rt::object!(
            deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                self.isolate(),
                make_unique_cached_data(cached_data.data, cached_data.length, BufferPolicy::BufferNotOwned)
            ))
        );
        check!(deserialize_thread.start(), c"deserialize_thread.Start()");
        deserialize_thread.join();
        let source_code = self.new_string(c"function bar() { return 142; }".p());
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::new(
                source_code,
                cached_data.release(),
                Ptr::to(&mut rt::scoped(deserialize_thread.take_task()).0).release()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.context(),
            source.p(),
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(source.get_cached_data().rejected, c"source.GetCachedData()->rejected");
        check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
        let _cmp = cmp_eq_impl_local(
            Ptr::to(&mut self.run_global_func(c"bar".p())),
            Ptr::to(&mut Integer::make(self.isolate(), 142)),
        );
        rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"bar\") == v8::Integer::New(isolate(), 142)");
    }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_REJECTS_DIFFERENT_SOURCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_deserialize_test_off_thread_deserialize_rejects_different_source_test_test_info() {
    *DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_REJECTS_DIFFERENT_SOURCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeserializeTest".p(), rt::zeroed!(allocator<i8>))).0), c"OffThreadDeserializeRejectsDifferentSource".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 417)).0), get_type_id_deserialize_test(), SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 417), SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 417), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeserializeTestOffThreadDeserializeRejectsDifferentSourceTest>(TestFactoryImpl::<DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest>::new_deserialize_test_off_thread_deserialize_rejects_different_source_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeserializeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_REJECTS_DIFFERENT_SOURCE_TEST_VTABLE));
        // Check that off-thread deserialization works.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeserializeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestOffThreadDeserializeRejectsDifferentSourceTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest),
    pub delete: unsafe fn(*mut DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest),
    pub set_up: unsafe fn(*mut DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest),
    pub tear_down: unsafe fn(*mut DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest),
    pub test_body: unsafe fn(*mut DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest),
    pub setup: unsafe fn(
        *mut DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_REJECTS_DIFFERENT_SOURCE_TEST_VTABLE: rt::Const<(
    rt::VTable<DeserializeTestOffThreadDeserializeRejectsDifferentSourceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeserializeTestOffThreadDeserializeRejectsDifferentSourceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeStarterThread {
    pub base: Thread,
    pub isolate: Ptr<Isolate>,
    pub cached_data: Ptr<CachedData>,
    pub task: unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>,
}

rt::derives!(DeserializeStarterThread, base: Thread);

#[cfg(not(feature = "libv8.so"))]
impl DeserializeStarterThread {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DESERIALIZE_STARTER_THREAD_VTABLE));
        self.task.destroy::<(), (), (), ()>();
        Thread::destroy(self);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, cached_data: Ptr<CachedData>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"DeserializeStarterThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(DESERIALIZE_STARTER_THREAD_VTABLE));
        self.m().isolate = isolate;
        self.m().cached_data = cached_data;
        self.m().task = unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::new();
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            deserialize_thread =
                DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache_on_background(
                    self.isolate,
                    make_unique_cached_data(
                        self.cached_data.data,
                        self.cached_data.length,
                        BufferPolicy::BufferNotOwned
                    )
                ))
        );
        check!(deserialize_thread.start(), c"deserialize_thread.Start()");
        deserialize_thread.join();
        self.task.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(deserialize_thread.take_task()).0));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn take_task(&self) -> unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>> {
        unique_ptr::new_move(self.task.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeStarterThreadVtable {
    pub destroy: unsafe fn(*mut DeserializeStarterThread),
    pub delete: unsafe fn(*mut DeserializeStarterThread),
    pub run: unsafe fn(*mut DeserializeStarterThread),
    pub notify_started_and_dispatch: unsafe fn(*mut DeserializeStarterThread),
    pub dispatch: unsafe fn(*mut DeserializeStarterThread),
}

#[cfg(feature = "unittests")]
impl rt::Destroy for DeserializeStarterThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeserializeStarterThread) { DeserializeStarterThread::destroy(&*this) }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_STARTER_THREAD_VTABLE: rt::Const<(rt::VTable<DeserializeStarterThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeserializeStarterThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

/// Check that off-thread deserialization started from a background thread works.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest, base: DeserializeTest);

#[cfg(feature = "unittests")]
impl DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        {
            rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
            let source_code = self.new_string(c"function foo() { return 42; }".p());
            let script = Ptr::to(&mut Script::compile(self.context(), source_code, Ptr::null())).to_local_checked();
            check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
            let _cmp = cmp_eq_impl_local(
                Ptr::to(&mut self.run_global_func(c"foo".p())),
                Ptr::to(&mut Integer::make(self.isolate(), 42)),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
            cached_data.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache(script.get_unbound_script()));
        }
        rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
        rt::object!(
            deserialize_starter_thread = DeserializeStarterThread::construct(self.isolate(), cached_data.get())
        );
        check!(deserialize_starter_thread.start(), c"deserialize_starter_thread.Start()");
        // Check that code execution works wille the DeserializeStarterThread
        // staring a ConsumeCodeCacheTask.
        let other_source_code = self.new_string(c"function bar() { return 21; }".p());
        let other_script =
            Ptr::to(&mut Script::compile(self.context(), other_source_code, Ptr::null())).to_local_checked();
        check!(!other_script.run(self.context()).is_empty(), c"!other_script->Run(context()).IsEmpty()");
        let _cmp = cmp_eq_impl_local(
            Ptr::to(&mut self.run_global_func(c"bar".p())),
            Ptr::to(&mut Integer::make(self.isolate(), 21)),
        );
        rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"bar\") == Integer::New(isolate(), 21)");
        deserialize_starter_thread.join();
        let source_code = self.new_string(c"function foo() { return 42; }".p());
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::new(
                source_code,
                cached_data.release(),
                Ptr::to(&mut rt::scoped(deserialize_starter_thread.take_task()).0).release()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.context(),
            source.p(),
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(!source.get_cached_data().rejected, c"!source.GetCachedData()->rejected");
        check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
        let _cmp = cmp_eq_impl_local(
            Ptr::to(&mut self.run_global_func(c"foo".p())),
            Ptr::to(&mut Integer::make(self.isolate(), 42)),
        );
        rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == v8::Integer::New(isolate(), 42)");
    }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_STARTED_FROM_BACKGROUND_THREAD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_deserialize_test_off_thread_deserialize_started_from_background_thread_test_test_info() {
    *DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_STARTED_FROM_BACKGROUND_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeserializeTest".p(), rt::zeroed!(allocator<i8>))).0), c"OffThreadDeserializeStartedFromBackgroundThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 489)).0), get_type_id_deserialize_test(), SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 489), SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 489), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest>(TestFactoryImpl::<DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest>::new_deserialize_test_off_thread_deserialize_started_from_background_thread_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeserializeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_STARTED_FROM_BACKGROUND_THREAD_TEST_VTABLE));
        // Check that off-thread deserialization started from a background thread works.
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeserializeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest),
    pub delete: unsafe fn(*mut DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest),
    pub set_up: unsafe fn(*mut DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest),
    pub tear_down: unsafe fn(*mut DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest),
    pub test_body: unsafe fn(*mut DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest),
    pub setup: unsafe fn(
        *mut DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_STARTED_FROM_BACKGROUND_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// This class is a dynamic wrapper for v8::ScriptOrigin, using v8::Global for
/// its fields, instead of v8::Local. Therefore, it can be used in tests such as
/// the ones below, which explicitly disable conservative stack scanning. In such
/// tests, using v8::ScriptOrigin in configurations where v8::Local is a direct
/// pointer (i.e., with v8_enable_direct_handle=true) would have been incorrect.
/// Without CSS, the GC could miss an object referenced by a v8::Local (if it was
/// not otherwise retained). Or, even if the object was retained, the GC could
/// move it without updating the v8::Local. In both cases, the v8::Local would
/// contain an invalid direct pointer after GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentScriptOrigin {
    pub isolate: Ptr<Isolate>,
    pub resource_name: Global<Value>,
}

impl PersistentScriptOrigin {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, resource_name: Local<Value>) -> Self {
        Self { isolate, resource_name: Global::with_isolate(isolate, resource_name) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.resource_name.reset();
        self.resource_name.destroy();
    }

    #[inline]
    pub unsafe fn as_script_origin(&self) -> ScriptOrigin {
        rt::local!(
            v = ScriptOrigin::construct(
                self.resource_name.get(self.isolate),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        *v
    }
}

impl rt::Destroy for PersistentScriptOrigin {
    #[inline(always)]
    unsafe fn destroy(this: *mut PersistentScriptOrigin) { PersistentScriptOrigin::destroy(&*this) }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTest, base: DeserializeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeserializeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MERGE_DESERIALIZED_CODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeserializeTest::destroy(self); }
}

/// Objects from the Script's object graph whose lifetimes and connectedness
/// are useful to track.
#[cfg(feature = "unittests")]
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScriptObject {
    Script,
    ToplevelSfi,
    ToplevelFunctionData,
    ToplevelFeedbackMetadata,
    EagerSfi,
    EagerFunctionData,
    EagerFeedbackMetadata,
    IifeSfi,
    IifeFunctionData,
    IifeFeedbackMetadata,
    LazySfi,
    ScriptObjectsCount,
}

#[cfg(feature = "unittests")]
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScriptObjectFlag {
    None,
    ScriptFlag,
    ToplevelSfiFlag,
    ToplevelFunctionDataFlag = 4,
    ToplevelFeedbackMetadataFlag = 8,
    EagerSfiFlag = 16,
    EagerFunctionDataFlag = 32,
    EagerFeedbackMetadataFlag = 64,
    IifeSfiFlag = 128,
    IifeFunctionDataFlag = 256,
    IifeFeedbackMetadataFlag = 512,
    LazySfiFlag = 1024,
    AllScriptObjects = 2047,
    AllCompiledSfis = 146,
    AllSfis = 1170,
    EagerAndLazy = 1040,
    ToplevelEagerAndLazy = 1042,
    ToplevelAndEager = 18,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeThread {
    pub base: Thread,
    pub task: Ptr<ConsumeCodeCacheTask>,
}

rt::derives!(MergeThread, base: Thread);

impl MergeThread {
    #[inline]
    pub unsafe fn construct(&self, task: Ptr<ConsumeCodeCacheTask>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"MergeThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(MERGE_THREAD_VTABLE));
        self.m().task = task;
    }

    #[inline]
    pub unsafe fn run(&self) { self.task.merge_with_existing_script(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeThreadVtable {
    pub destroy: unsafe fn(*mut MergeThread),
    pub delete: unsafe fn(*mut MergeThread),
    pub run: unsafe fn(*mut MergeThread),
    pub notify_started_and_dispatch: unsafe fn(*mut MergeThread),
    pub dispatch: unsafe fn(*mut MergeThread),
}

impl rt::Destroy for MergeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut MergeThread) { MergeThread::destroy(&*this) }
}

/// The source code used in these tests.
pub static SOURCE_CODE: rt::Const<[i8; 336]> = rt::Const::new(rt::chars(b"\n    // Looks like an IIFE but isn't, to get eagerly parsed:\n    { let captured = 10;\n      var eager = (function () {\n        // Actual IIFE, also eagerly parsed:\n        return (function iife() {\n          return captured, 42;\n        })();\n      });\n      // Lazily parsed:\n      var lazy = function () { return eager(); };\n    }\n  "));

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTest {
    #[inline]
    pub unsafe fn get_shared_function_info<T: Copy, U: Copy>(function_or_script: Local<T>) -> Tagged<SharedFunctionInfo>
    where
        Utils: OpenDirectHandle<T, U>,
    {
        let i_function = cast::<JSFunction, U, _, DirectHandle<JSFunction>>(
            <Utils as OpenDirectHandle<T, U>>::open_direct_handle(function_or_script.deref()),
        );
        i_function.shared()
    }

    #[inline]
    pub unsafe fn extract_shared_function_info_data(
        sfi: Tagged<SharedFunctionInfo>,
        i_isolate: Ptr<isolate::Isolate>,
    ) -> TaggedObject {
        let data = sfi.get_trusted_data(IsolateForSandbox::from_isolate(i_isolate));
        // BytecodeArrays live in trusted space and so cannot be referenced through
        // tagged/compressed pointers from e.g. a FixedArray. Instead, we need to
        // use their in-sandbox wrapper object for that purpose.
        let mut bytes = <Tagged<BytecodeArray>>::new();
        if try_cast_tagged_union::<BytecodeArray, _, _, _, CastTraitsBytecodeArray, _>(data, bytes.p()) {
            return TaggedObject::from_tagged_impl(bytes.wrapper().base.base);
        }
        cast::<Object, Union<Smi, TrustedObject>, _, _>(data)
    }

    #[inline]
    pub unsafe fn validate_standalone_graph_and_populate_array(
        &self,
        toplevel_sfi: Tagged<SharedFunctionInfo>,
        array: Tagged<WeakFixedArray>,
        i_isolate: Ptr<isolate::Isolate>,
        lazy_should_be_compiled: bool,
        eager_should_be_compiled: bool,
    ) {
        check!(toplevel_sfi.is_compiled(), c"toplevel_sfi->is_compiled()");
        array.set_value(
            ScriptObject::ToplevelSfi as u32,
            TaggedUnion::from_tagged_weak(make_weak(toplevel_sfi)),
            DEFAULT_MODE,
        );
        array.set_value(
            ScriptObject::ToplevelFunctionData as u32,
            make_weak_or_smi(Self::extract_shared_function_info_data(toplevel_sfi, i_isolate)),
            DEFAULT_MODE,
        );
        array.set_value(
            ScriptObject::ToplevelFeedbackMetadata as u32,
            TaggedUnion::from_tagged_weak(make_weak(toplevel_sfi.feedback_metadata())),
            DEFAULT_MODE,
        );
        let script = cast::<script::Script, HeapObject, _, Tagged<script::Script>>(toplevel_sfi.script());
        array.set_value(ScriptObject::Script as u32, TaggedUnion::from_tagged_weak(make_weak(script)), DEFAULT_MODE);
        let sfis = script.infos();
        check_eq_3!(*Ptr::to(&mut sfis.length()).value_move(), 4, c"sfis->length().value() == 4");
        let _cmp = cmp_eq_impl_maybe_object(sfis.get(0), make_weak(toplevel_sfi));
        rt::check!(_cmp, v8_fatal, c"sfis->get(0) == MakeWeak(toplevel_sfi)");
        let eager = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(
            sfis.get(1).get_heap_object_assume_weak_weak(),
        );
        check_eq!(eager.is_compiled(), eager_should_be_compiled, c"eager->is_compiled() == eager_should_be_compiled");
        array.set_value(ScriptObject::EagerSfi as u32, TaggedUnion::from_tagged_weak(make_weak(eager)), DEFAULT_MODE);
        if eager_should_be_compiled {
            array.set_value(
                ScriptObject::EagerFunctionData as u32,
                make_weak_or_smi(Self::extract_shared_function_info_data(eager, i_isolate)),
                DEFAULT_MODE,
            );
            array.set_value(
                ScriptObject::EagerFeedbackMetadata as u32,
                TaggedUnion::from_tagged_weak(make_weak(eager.feedback_metadata())),
                DEFAULT_MODE,
            );
            let iife = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(
                sfis.get(2).get_heap_object_assume_weak_weak(),
            );
            check!(iife.is_compiled(), c"iife->is_compiled()");
            array.set_value(ScriptObject::IifeSfi as u32, TaggedUnion::from_tagged_weak(make_weak(iife)), DEFAULT_MODE);
            array.set_value(
                ScriptObject::IifeFunctionData as u32,
                make_weak_or_smi(Self::extract_shared_function_info_data(iife, i_isolate)),
                DEFAULT_MODE,
            );
            array.set_value(
                ScriptObject::IifeFeedbackMetadata as u32,
                TaggedUnion::from_tagged_weak(make_weak(iife.feedback_metadata())),
                DEFAULT_MODE,
            );
        }
        let lazy = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(
            sfis.get(3).get_heap_object_assume_weak_weak(),
        );
        check_eq!(lazy.is_compiled(), lazy_should_be_compiled, c"lazy->is_compiled() == lazy_should_be_compiled");
        array.set_value(ScriptObject::LazySfi as u32, TaggedUnion::from_tagged_weak(make_weak(lazy)), DEFAULT_MODE);
    }

    #[inline]
    pub unsafe fn age_bytecode_and_gc(
        &self,
        sfis_to_age: ScriptObjectFlag,
        original_objects: Handle_2<WeakFixedArray>,
        i_isolate: Ptr<isolate::Isolate>,
    ) {
        for index in 0..ScriptObject::ScriptObjectsCount as i32 {
            if (sfis_to_age as i32 & (1 << index)) == 1 << index {
                let sfi = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(
                    original_objects.get(index as u32).get_heap_object_assume_weak_weak(),
                );
                SharedFunctionInfo::ensure_old_for_testing(sfi);
            }
        }
        invoke_major_gc(i_isolate);
        // A second round of GC is necessary in case incremental marking had already
        // started before the bytecode was aged.
        invoke_major_gc(i_isolate);
    }
}

impl MergeThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MergeThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }
}

pub static MERGE_THREAD_VTABLE: rt::Const<(rt::VTable<MergeThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTest {
    #[inline]
    pub unsafe fn retain_objects(
        &self,
        to_retain: ScriptObjectFlag,
        original_objects: Tagged<WeakFixedArray>,
        retained_original_objects: Tagged<FixedArray>,
        i_isolate: Ptr<isolate::Isolate>,
    ) {
        for index in 0..ScriptObject::ScriptObjectsCount as i32 {
            if (to_retain as i32 & (1 << index)) == 1 << index {
                let maybe = original_objects.get(index as u32);
                let mut heap_object = TaggedHeapObject::new();
                if maybe.get_heap_object_if_weak_weak(heap_object.p()) {
                    retained_original_objects.set_value(
                        index as u32,
                        TaggedObject::from_tagged_impl(heap_object.base),
                        DEFAULT_MODE,
                    );
                    continue;
                }
            }
            retained_original_objects.set_value(
                index as u32,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(i_isolate).undefined_value().base.base.base),
                DEFAULT_MODE,
            );
        }
    }

    #[inline]
    pub unsafe fn test_off_thread_merge(
        &self,
        retained_before_background_merge: ScriptObjectFlag,
        aged_before_background_merge: ScriptObjectFlag,
        run_code_after_background_merge: bool,
        retained_after_background_merge: ScriptObjectFlag,
        aged_after_background_merge: ScriptObjectFlag,
        lazy_should_be_compiled: bool,
        eager_should_be_compiled: bool,
    ) {
        V8_FLAGS.merge_background_deserialized_script_with_compilation_cache.set(true);
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(scope = IsolateAndContextScope::construct(self.p().cast()));
        let i_isolate = self.isolate().cast::<isolate::Isolate>();
        rt::scoped!(
            PersistentScriptOrigin,
            default_origin = PersistentScriptOrigin::new(
                self.isolate(),
                Local::from_local(self.new_string(Ptr::new(rt::EMPTY.as_ptr())))
            )
        );
        let original_objects =
            i_isolate.factory().new_weak_fixed_array(ScriptObject::ScriptObjectsCount as u32, AllocationType::Young);
        let retained_original_objects = i_isolate.factory().new_fixed_array(
            ScriptObject::ScriptObjectsCount as u32,
            AllocationType::Young,
            AllocationHint::new(),
        );
        let new_objects =
            i_isolate.factory().new_weak_fixed_array(ScriptObject::ScriptObjectsCount as u32, AllocationType::Young);
        rt::scoped!(Global<Script>, original_script = Global::<Script>::new());
        // Compile the script for the first time, to both populate the Isolate
        // compilation cache and produce code cache data.
        {
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            let mut origin = default_origin.as_script_origin();
            let script =
                Ptr::to(&mut Script::compile(self.context(), self.new_string(SOURCE_CODE.p().cast()), origin.p()))
                    .to_local_checked();
            self.validate_standalone_graph_and_populate_array(
                Self::get_shared_function_info(script),
                original_objects.deref(),
                i_isolate,
                false,
                true,
            );
            self.retain_objects(
                retained_before_background_merge,
                original_objects.deref(),
                retained_original_objects.deref(),
                i_isolate,
            );
            cached_data.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache(script.get_unbound_script()));
            if run_code_after_background_merge {
                // We must retain the v8::Script (a JSFunction) so we can run it later.
                original_script.reset_with_isolate(self.isolate(), script.p());
                // It doesn't make any sense to configure a test case which says it
                // doesn't want to retain the toplevel SFI but does want to run the
                // script later.
                check_4!(
                    retained_before_background_merge as i32 & ScriptObjectFlag::ToplevelSfiFlag as i32,
                    c"retained_before_background_merge & kToplevelSfiFlag"
                );
            }
        }
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::object!(
                no_css_scope = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
            );
            self.age_bytecode_and_gc(aged_before_background_merge, original_objects, i_isolate);
        }
        rt::object!(
            deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                self.isolate(),
                make_unique_cached_data(cached_data.data, cached_data.length, BufferPolicy::BufferNotOwned)
            ))
        );
        check!(deserialize_thread.start(), c"deserialize_thread.Start()");
        deserialize_thread.join();
        rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = deserialize_thread.take_task());
        task.source_text_available(
            self.isolate(),
            self.new_string(SOURCE_CODE.p().cast()),
            Ptr::to(&mut default_origin.as_script_origin()),
        );
        // If the top-level SFI was retained and not flushed, then no merge is
        // necessary because the results from the deserialization will be discarded.
        // If nothing at all was retained, then no merge is necessary because the
        // original Script is no longer in the compilation cache. Otherwise, a merge
        // is necessary.
        let merge_expected = !matches!(retained_before_background_merge, ScriptObjectFlag::None)
            && ((retained_before_background_merge as i32 & ScriptObjectFlag::ToplevelSfiFlag as i32) == 0
                || (aged_before_background_merge as i32 & ScriptObjectFlag::ToplevelSfiFlag as i32) != 0);
        check_eq!(
            merge_expected,
            task.should_merge_with_existing_script(),
            c"merge_expected == task->ShouldMergeWithExistingScript()"
        );
        if merge_expected {
            rt::object!(merge_thread = MergeThread::construct(task.get()));
            check!(merge_thread.start(), c"merge_thread.Start()");
            merge_thread.join();
        }
        if run_code_after_background_merge {
            let script = original_script.get(self.isolate());
            check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
            let _cmp = cmp_eq_impl_local(
                Ptr::to(&mut self.run_global_func(c"lazy".p())),
                Ptr::to(&mut Integer::make(self.isolate(), 42)),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"lazy\") == v8::Integer::New(isolate(), 42)");
            // lazy_should_be_compiled
            self.validate_standalone_graph_and_populate_array(
                Self::get_shared_function_info(script),
                original_objects.deref(),
                i_isolate,
                true,
                true,
            );
        }
        self.retain_objects(
            retained_after_background_merge,
            original_objects.deref(),
            retained_original_objects.deref(),
            i_isolate,
        );
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::object!(
                no_css_scope = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
            );
            self.age_bytecode_and_gc(aged_after_background_merge, original_objects, i_isolate);
        }
        rt::scoped!(Global<Script>, new_script = Global::<Script>::new());
        {
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    self.new_string(SOURCE_CODE.p().cast()),
                    Ptr::to(&mut default_origin.as_script_origin()),
                    cached_data.release(),
                    task.release()
                )
            );
            let script = Ptr::to(&mut ScriptCompiler::compile(
                self.context(),
                source.p(),
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            new_script.reset_with_isolate(self.isolate(), script.p());
            check!(!source.get_cached_data().rejected, c"!source.GetCachedData()->rejected");
            self.validate_standalone_graph_and_populate_array(
                Self::get_shared_function_info(script),
                new_objects.deref(),
                i_isolate,
                lazy_should_be_compiled,
                eager_should_be_compiled,
            );
        }
        // At this point, the original_objects array might still have pointers to
        // some old discarded content, such as UncompiledData from flushed
        // functions. GC again to clear it all out.
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::object!(
                no_css_scope = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
            );
            invoke_major_gc(i_isolate);
        }
        // All tracked objects from the original Script should have been reused if
        // they're still alive.
        for index in 0..ScriptObject::ScriptObjectsCount as i32 {
            if original_objects.get(index as u32).is_weak_weak() && new_objects.get(index as u32).is_weak_weak() {
                let _cmp =
                    cmp_eq_impl_lhs_maybe_object(original_objects.get(index as u32), new_objects.get(index as u32));
                rt::check!(_cmp, v8_fatal, c"original_objects->get(index) == new_objects->get(index)");
            }
        }
        check!(
            !new_script.get(self.isolate()).run(self.context()).is_empty(),
            c"!new_script.Get(isolate())->Run(context()).IsEmpty()"
        );
        let _cmp = cmp_eq_impl_local(
            Ptr::to(&mut self.run_global_func(c"lazy".p())),
            Ptr::to(&mut Integer::make(self.isolate(), 42)),
        );
        rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"lazy\") == v8::Integer::New(isolate(), 42)");
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTest),
    pub setup: unsafe fn(*mut MergeDeserializedCodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_VTABLE: rt::Const<(rt::VTable<MergeDeserializedCodeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MergeDeserializedCodeTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub trait OpenDirectHandle<T, U>: Sized {
    unsafe fn open_direct_handle(that: Ptr<T>) -> DirectHandle<U>;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest {
    pub unsafe fn test_body(&self) {
        // Retain everything; age nothing.
        self.test_off_thread_merge(
            /* retained_before_background_merge */ ScriptObjectFlag::AllScriptObjects,
            /* aged_before_background_merge */ ScriptObjectFlag::None,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ ScriptObjectFlag::AllScriptObjects,
            ScriptObjectFlag::None,
            false,
            true,
        ); // aged_after_background_merge
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ALREADY_COMPILED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_no_merge_when_already_compiled_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ALREADY_COMPILED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoMergeWhenAlreadyCompiled".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 877)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 877), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 877), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest>(TestFactoryImpl::<MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest>::new_merge_deserialized_code_test_no_merge_when_already_compiled_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ALREADY_COMPILED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest),
    pub setup:
        unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ALREADY_COMPILED_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest {
    pub unsafe fn test_body(&self) {
        // Retain nothing.
        self.test_off_thread_merge(
            /* retained_before_background_merge */ ScriptObjectFlag::None,
            /* aged_before_background_merge */ ScriptObjectFlag::None,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ ScriptObjectFlag::None,
            ScriptObjectFlag::None,
            false,
            true,
        ); // aged_after_background_merge
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ORIGINAL_WAS_DISCARDED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_no_merge_when_original_was_discarded_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ORIGINAL_WAS_DISCARDED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoMergeWhenOriginalWasDiscarded".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 886)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 886), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 886), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest>(TestFactoryImpl::<MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest>::new_merge_deserialized_code_test_no_merge_when_original_was_discarded_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ORIGINAL_WAS_DISCARDED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ORIGINAL_WAS_DISCARDED_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest {
    pub unsafe fn test_body(&self) {
        // The original top-level SFI is retained by the background merge task even
        // though other retainers are discarded.
        self.test_off_thread_merge(
            /* retained_before_background_merge */ ScriptObjectFlag::AllScriptObjects,
            /* aged_before_background_merge */ ScriptObjectFlag::None,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ ScriptObjectFlag::None,
            ScriptObjectFlag::None,
            false,
            true,
        ); // aged_after_background_merge
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ORIGINAL_WAS_DISCARDED_LATE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_no_merge_when_original_was_discarded_late_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ORIGINAL_WAS_DISCARDED_LATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoMergeWhenOriginalWasDiscardedLate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 895)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 895), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 895), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest>(TestFactoryImpl::<MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest>::new_merge_deserialized_code_test_no_merge_when_original_was_discarded_late_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ORIGINAL_WAS_DISCARDED_LATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ORIGINAL_WAS_DISCARDED_LATE_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeIntoFlushedSFIsTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestMergeIntoFlushedSFIsTest, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeIntoFlushedSFIsTest {
    pub unsafe fn test_body(&self) {
        // Retain all SFIs but age them.
        self.test_off_thread_merge(
            /* retained_before_background_merge */ ScriptObjectFlag::AllSfis,
            /* aged_before_background_merge */ ScriptObjectFlag::AllCompiledSfis,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ ScriptObjectFlag::AllSfis,
            ScriptObjectFlag::None,
            false,
            true,
        ); // aged_after_background_merge
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_INTO_FLUSHED_SFIS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_merge_into_flushed_sfis_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MERGE_INTO_FLUSHED_SFIS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeIntoFlushedSFIs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 905)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 905), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 905), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestMergeIntoFlushedSFIsTest>(TestFactoryImpl::<MergeDeserializedCodeTestMergeIntoFlushedSFIsTest>::new_merge_deserialized_code_test_merge_into_flushed_sfis_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeIntoFlushedSFIsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MERGE_DESERIALIZED_CODE_TEST_MERGE_INTO_FLUSHED_SFIS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeIntoFlushedSFIsTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMergeIntoFlushedSFIsTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMergeIntoFlushedSFIsTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMergeIntoFlushedSFIsTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMergeIntoFlushedSFIsTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMergeIntoFlushedSFIsTest),
    pub setup: unsafe fn(*mut MergeDeserializedCodeTestMergeIntoFlushedSFIsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_INTO_FLUSHED_SFIS_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestMergeIntoFlushedSFIsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeDeserializedCodeTestMergeIntoFlushedSFIsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeBasicTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestMergeBasicTest, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeBasicTest {
    pub unsafe fn test_body(&self) {
        // Retain the eager and lazy functions; discard the top-level SFI.
        // This is a common scenario which requires a merge.
        self.test_off_thread_merge(
            /* retained_before_background_merge */ ScriptObjectFlag::EagerAndLazy,
            /* aged_before_background_merge */ ScriptObjectFlag::ToplevelSfiFlag,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ ScriptObjectFlag::None,
            ScriptObjectFlag::None,
            false,
            true,
        ); // aged_after_background_merge
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_merge_basic_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeBasic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 914)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 914), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 914), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestMergeBasicTest>(TestFactoryImpl::<MergeDeserializedCodeTestMergeBasicTest>::new_merge_deserialized_code_test_merge_basic_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeBasicTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicTest),
    pub setup: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestMergeBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeDeserializedCodeTestMergeBasicTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeBasicWithFlushingTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestMergeBasicWithFlushingTest, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeBasicWithFlushingTest {
    pub unsafe fn test_body(&self) {
        // Retain the eager and lazy functions; discard the top-level SFI.
        // Also flush the eager function, which discards the IIFE.
        // This is a common scenario which requires a merge.
        self.test_off_thread_merge(
            /* retained_before_background_merge */ ScriptObjectFlag::EagerAndLazy,
            /* aged_before_background_merge */ ScriptObjectFlag::ToplevelAndEager,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ ScriptObjectFlag::None,
            ScriptObjectFlag::None,
            false,
            true,
        ); // aged_after_background_merge
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_WITH_FLUSHING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_merge_basic_with_flushing_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_WITH_FLUSHING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeBasicWithFlushing".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 924)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 924), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 924), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestMergeBasicWithFlushingTest>(TestFactoryImpl::<MergeDeserializedCodeTestMergeBasicWithFlushingTest>::new_merge_deserialized_code_test_merge_basic_with_flushing_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeBasicWithFlushingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_WITH_FLUSHING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeBasicWithFlushingTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithFlushingTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithFlushingTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithFlushingTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithFlushingTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithFlushingTest),
    pub setup:
        unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithFlushingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_WITH_FLUSHING_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestMergeBasicWithFlushingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeDeserializedCodeTestMergeBasicWithFlushingTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeBasicWithLateFlushingTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestMergeBasicWithLateFlushingTest, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeBasicWithLateFlushingTest {
    pub unsafe fn test_body(&self) {
        // Flush the eager function after the background merge has taken place. In
        // this case, the data from the background thread points to the eager SFI but
        // not its bytecode, so the end result is that the eager SFI is not compiled
        // after completion on the main thread.
        self.test_off_thread_merge(
            /* retained_before_background_merge */ ScriptObjectFlag::EagerAndLazy,
            /* aged_before_background_merge */ ScriptObjectFlag::ToplevelSfiFlag,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ ScriptObjectFlag::None,
            /* aged_after_background_merge */ ScriptObjectFlag::EagerSfiFlag,
            /* lazy_should_be_compiled */ false,
            false,
        ); // eager_should_be_compiled
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_WITH_LATE_FLUSHING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_merge_basic_with_late_flushing_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_WITH_LATE_FLUSHING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeBasicWithLateFlushing".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 935)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 935), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 935), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestMergeBasicWithLateFlushingTest>(TestFactoryImpl::<MergeDeserializedCodeTestMergeBasicWithLateFlushingTest>::new_merge_deserialized_code_test_merge_basic_with_late_flushing_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeBasicWithLateFlushingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_WITH_LATE_FLUSHING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeBasicWithLateFlushingTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithLateFlushingTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithLateFlushingTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithLateFlushingTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithLateFlushingTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithLateFlushingTest),
    pub setup:
        unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithLateFlushingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_WITH_LATE_FLUSHING_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestMergeBasicWithLateFlushingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeDeserializedCodeTestMergeBasicWithLateFlushingTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest {
    pub unsafe fn test_body(&self) {
        // The original script is run after the background merge, causing the
        // top-level SFI and lazy SFI to become compiled. However, no SFIs are
        // created when running the script, so the main thread needn't redo the merge.
        self.test_off_thread_merge(
            /* retained_before_background_merge */ ScriptObjectFlag::ToplevelEagerAndLazy,
            /* aged_before_background_merge */ ScriptObjectFlag::ToplevelSfiFlag,
            /* run_code_after_background_merge */ true,
            /* retained_after_background_merge */ ScriptObjectFlag::AllScriptObjects,
            /* aged_after_background_merge */ ScriptObjectFlag::None,
            true,
            true,
        ); // lazy_should_be_compiled
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_RUN_SCRIPT_BUT_NO_RE_MERGE_NECESSARY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_run_script_but_no_re_merge_necessary_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_RUN_SCRIPT_BUT_NO_RE_MERGE_NECESSARY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunScriptButNoReMergeNecessary".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 949)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 949), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 949), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest>(TestFactoryImpl::<MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest>::new_merge_deserialized_code_test_run_script_but_no_re_merge_necessary_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MERGE_DESERIALIZED_CODE_TEST_RUN_SCRIPT_BUT_NO_RE_MERGE_NECESSARY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_RUN_SCRIPT_BUT_NO_RE_MERGE_NECESSARY_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMainThreadReMergeTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestMainThreadReMergeTest, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMainThreadReMergeTest {
    pub unsafe fn test_body(&self) {
        // By flushing the eager SFI early, we cause the IIFE SFI to disappear
        // entirely. When the original script runs after the background merge, the
        // IIFE SFI is recreated. Thus, the main thread must redo the merge.
        self.test_off_thread_merge(
            /* retained_before_background_merge */ ScriptObjectFlag::ToplevelEagerAndLazy,
            /* aged_before_background_merge */ ScriptObjectFlag::ToplevelAndEager,
            /* run_code_after_background_merge */ true,
            /* retained_after_background_merge */ ScriptObjectFlag::AllScriptObjects,
            /* aged_after_background_merge */ ScriptObjectFlag::ToplevelSfiFlag,
            true,
            true,
        ); // lazy_should_be_compiled
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MAIN_THREAD_RE_MERGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_main_thread_re_merge_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MAIN_THREAD_RE_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"MainThreadReMerge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 961)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 961), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 961), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestMainThreadReMergeTest>(TestFactoryImpl::<MergeDeserializedCodeTestMainThreadReMergeTest>::new_merge_deserialized_code_test_main_thread_re_merge_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMainThreadReMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MERGE_DESERIALIZED_CODE_TEST_MAIN_THREAD_RE_MERGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMainThreadReMergeTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMainThreadReMergeTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMainThreadReMergeTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMainThreadReMergeTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMainThreadReMergeTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMainThreadReMergeTest),
    pub setup: unsafe fn(*mut MergeDeserializedCodeTestMainThreadReMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MAIN_THREAD_RE_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestMainThreadReMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeDeserializedCodeTestMainThreadReMergeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestRegress1360024Test {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestRegress1360024Test, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestRegress1360024Test {
    pub unsafe fn test_body(&self) {
        // This test case triggers a re-merge on the main thread, similar to
        // MainThreadReMerge. However, it does not retain the lazy function's SFI at
        // any step, which causes the merge to use the SFI from the newly deserialized
        // script for that function. This exercises a bug in the original
        // implementation where the re-merging on the main thread would crash if the
        // merge algorithm had selected any uncompiled SFIs from the new script.
        self.test_off_thread_merge(
            /* retained_before_background_merge */ ScriptObjectFlag::ToplevelAndEager,
            /* aged_before_background_merge */ ScriptObjectFlag::ToplevelAndEager,
            /* run_code_after_background_merge */ true,
            /* retained_after_background_merge */ ScriptObjectFlag::ToplevelAndEager,
            /* aged_after_background_merge */ ScriptObjectFlag::ToplevelSfiFlag,
            true,
            true,
        ); // lazy_should_be_compiled
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_REGRESS1360024_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_regress1360024_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_REGRESS1360024_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"Regress1360024".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 973)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 973), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 973), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestRegress1360024Test>(TestFactoryImpl::<MergeDeserializedCodeTestRegress1360024Test>::new_merge_deserialized_code_test_regress1360024_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestRegress1360024Test {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MERGE_DESERIALIZED_CODE_TEST_REGRESS1360024_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestRegress1360024TestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestRegress1360024Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestRegress1360024Test),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestRegress1360024Test),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestRegress1360024Test),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestRegress1360024Test),
    pub setup: unsafe fn(*mut MergeDeserializedCodeTestRegress1360024Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_REGRESS1360024_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestRegress1360024TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeDeserializedCodeTestRegress1360024TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.merge_background_deserialized_script_with_compilation_cache.set(true);
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(scope = IsolateAndContextScope::construct(self.base.base.p()));
        let i_isolate = self.isolate().cast::<isolate::Isolate>();
        rt::scoped!(
            PersistentScriptOrigin,
            default_origin = PersistentScriptOrigin::new(
                self.isolate(),
                Local::from_local(self.new_string(Ptr::new(rt::EMPTY.as_ptr())))
            )
        );
        rt::scoped!(Global<Script>, original_script = Global::<Script>::new());
        // Compile the script for the first time, to both populate the Isolate
        // compilation cache and produce code cache data.
        {
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            let mut origin = default_origin.as_script_origin();
            let script = Ptr::to(&mut Script::compile(
                self.context(),
                self.new_string(TEST_BODY_SOURCE_CODE.p().cast()),
                origin.p(),
            ))
            .to_local_checked();
            cached_data.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache(script.get_unbound_script()));
            // Retain the v8::Script (a JSFunction) so we can run it later.
            original_script.reset_with_isolate(self.isolate(), script.p());
        }
        // Age the top-level bytecode so that the Isolate compilation cache will
        // contain only the Script.
        SharedFunctionInfo::ensure_old_for_testing(MergeDeserializedCodeTest::get_shared_function_info(
            original_script.get(self.isolate()),
        ));
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::object!(
                no_css_scope = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
            );
            invoke_major_gc(i_isolate);
            // A second round of GC is necessary in case incremental marking had already
            // started before the bytecode was aged.
            invoke_major_gc(i_isolate);
        }
        rt::object!(
            deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                self.isolate(),
                make_unique_cached_data(cached_data.data, cached_data.length, BufferPolicy::BufferNotOwned)
            ))
        );
        check!(deserialize_thread.start(), c"deserialize_thread.Start()");
        deserialize_thread.join();
        rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = deserialize_thread.take_task());
        // At this point, the cached script's top-level SFI is not compiled, so a
        // background merge is recommended.
        task.source_text_available(
            self.isolate(),
            self.new_string(TEST_BODY_SOURCE_CODE.p().cast()),
            Ptr::to(&mut default_origin.as_script_origin()),
        );
        check!(task.should_merge_with_existing_script(), c"task->ShouldMergeWithExistingScript()");
        // Run the original script, which will cause its top-level SFI to become
        // compiled again, and make the SFI for the nested function exist.
        check!(
            !original_script.get(self.isolate()).run(self.context()).is_empty(),
            c"!original_script.Get(isolate())->Run(context()).IsEmpty()"
        );
        // The background merge does nothing and requests no follow-up work on the
        // main thread because the original script has the same SFIs at the same level
        // of compiledness.
        rt::object!(merge_thread = MergeThread::construct(task.get()));
        check!(merge_thread.start(), c"merge_thread.Start()");
        merge_thread.join();
        // Complete compilation on the main thread. Even though no follow-up work is
        // required, this step should reuse the original script.
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                self.new_string(TEST_BODY_SOURCE_CODE.p().cast()),
                Ptr::to(&mut default_origin.as_script_origin()),
                cached_data.release(),
                task.release()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.context(),
            source.p(),
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check_eq_5!(
            MergeDeserializedCodeTest::get_shared_function_info(script),
            MergeDeserializedCodeTest::get_shared_function_info(original_script.get(self.isolate())),
            c"GetSharedFunctionInfo(script) == GetSharedFunctionInfo(original_script.Get(isolate()))"
        );
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_WITH_NO_FOLLOW_UP_WORK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_merge_with_no_follow_up_work_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MERGE_WITH_NO_FOLLOW_UP_WORK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeWithNoFollowUpWork".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 988)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 988), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 988), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestMergeWithNoFollowUpWorkTest>(TestFactoryImpl::<MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest>::new_merge_deserialized_code_test_merge_with_no_follow_up_work_test())).0).release().cast())
    };
}

pub static TEST_BODY_SOURCE_CODE: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"function f() {}"));

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MERGE_DESERIALIZED_CODE_TEST_MERGE_WITH_NO_FOLLOW_UP_WORK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeWithNoFollowUpWorkTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest),
    pub setup:
        unsafe fn(*mut MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_WITH_NO_FOLLOW_UP_WORK_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestMergeWithNoFollowUpWorkTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeDeserializedCodeTestMergeWithNoFollowUpWorkTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.merge_background_deserialized_script_with_compilation_cache.set(true);
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(scope = IsolateAndContextScope::construct(self.base.base.p()));
        let i_isolate = self.isolate().cast::<isolate::Isolate>();
        rt::scoped!(
            PersistentScriptOrigin,
            default_origin = PersistentScriptOrigin::new(
                self.isolate(),
                Local::from_local(self.new_string(Ptr::new(rt::EMPTY.as_ptr())))
            )
        );
        // Compile the script for the first time to produce code cache data.
        {
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            let mut origin = default_origin.as_script_origin();
            let script = Ptr::to(&mut Script::compile(
                self.context(),
                self.new_string(
                    MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_TEST_BODY_SOURCE_CODE
                        .p()
                        .cast(),
                ),
                origin.p(),
            ))
            .to_local_checked();
            check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
            // Cause the function to become compiled before creating the code cache.
            let expected = Ptr::to(&mut String::new_from_one_byte(
                self.isolate(),
                FUNCTION_TEXT.p().cast(),
                NewStringType::Normal,
                -1,
            ))
            .to_local_checked();
            let actual = self.run_global_func(c"f".p());
            check!(expected.strict_equals(actual), c"expected->StrictEquals(actual)");
            cached_data.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache(script.get_unbound_script()));
        }
        i_isolate.compilation_cache().clear();
        // Compile the script for the second time, but don't run the function 'f'.
        {
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            let mut origin = default_origin.as_script_origin();
            let script = Ptr::to(&mut Script::compile(
                self.context(),
                self.new_string(
                    MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_TEST_BODY_SOURCE_CODE
                        .p()
                        .cast(),
                ),
                origin.p(),
            ))
            .to_local_checked();
            check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
            // Age the top-level bytecode so that the Isolate compilation cache will
            // contain only the Script.
            SharedFunctionInfo::ensure_old_for_testing(MergeDeserializedCodeTest::get_shared_function_info(script));
        }
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::object!(
                no_css_scope = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
            );
            invoke_major_gc(i_isolate);
            // A second round of GC is necessary in case incremental marking had already
            // started before the bytecode was aged.
            invoke_major_gc(i_isolate);
        }
        rt::object!(
            deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                self.isolate(),
                make_unique_cached_data(cached_data.data, cached_data.length, BufferPolicy::BufferNotOwned)
            ))
        );
        check!(deserialize_thread.start(), c"deserialize_thread.Start()");
        deserialize_thread.join();
        rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = deserialize_thread.take_task());
        // At this point, the cached script's function 'f' is not compiled, but the
        // matching function in the deserialized graph is compiled, so a background
        // merge is recommended.
        task.source_text_available(
            self.isolate(),
            self.new_string(
                MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_TEST_BODY_SOURCE_CODE.p().cast(),
            ),
            Ptr::to(&mut default_origin.as_script_origin()),
        );
        check!(task.should_merge_with_existing_script(), c"task->ShouldMergeWithExistingScript()");
        rt::object!(merge_thread = MergeThread::construct(task.get()));
        check!(merge_thread.start(), c"merge_thread.Start()");
        merge_thread.join();
        // Complete compilation on the main thread. This step installs compiled data
        // for the function 'f'.
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                self.new_string(
                    MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_TEST_BODY_SOURCE_CODE
                        .p()
                        .cast()
                ),
                Ptr::to(&mut default_origin.as_script_origin()),
                cached_data.release(),
                task.release()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.context(),
            source.p(),
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
        // Ensure that we can get the string representation of 'f', which requires the
        // ScopeInfo to be set correctly.
        let expected = Ptr::to(&mut String::new_from_one_byte(
            self.isolate(),
            FUNCTION_TEXT.p().cast(),
            NewStringType::Normal,
            -1,
        ))
        .to_local_checked();
        let actual = self.run_global_func(c"f".p());
        check!(expected.strict_equals(actual), c"expected->StrictEquals(actual)");
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_merge_that_compiles_lazy_function_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeThatCompilesLazyFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1072)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 1072), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 1072), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest>(TestFactoryImpl::<MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest>::new_merge_deserialized_code_test_merge_that_compiles_lazy_function_test())).0).release().cast())
    };
}

pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_TEST_BODY_SOURCE_CODE: rt::Const<
    [i8; 65],
> = rt::Const::new(rt::chars(b"var f = function () {var s = f.toString(); f = null; return s;};"));

pub static FUNCTION_TEXT: rt::Const<[u8; 56]> = rt::Const::new(rt::filled(
    [
        102u8, 117, 110, 99, 116, 105, 111, 110, 32, 40, 41, 32, 123, 118, 97, 114, 32, 115, 32, 61, 32, 102, 46, 116,
        111, 83, 116, 114, 105, 110, 103, 40, 41, 59, 32, 102, 32, 61, 32, 110, 117, 108, 108, 59, 32, 114, 101, 116,
        117, 114, 110, 32, 115, 59, 125,
    ],
    0u8,
));

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.merge_background_deserialized_script_with_compilation_cache.set(true);
        V8_FLAGS.verify_code_merge.set(true);
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(scope = IsolateAndContextScope::construct(self.base.base.p()));
        let i_isolate = self.isolate().cast::<isolate::Isolate>();
        rt::scoped!(
            PersistentScriptOrigin,
            default_origin = PersistentScriptOrigin::new(
                self.isolate(),
                Local::from_local(self.new_string(Ptr::new(rt::EMPTY.as_ptr())))
            )
        );
        // Compile the script for the first time to produce code cache data.
        {
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            let mut origin = default_origin.as_script_origin();
            let script = Ptr::to(&mut Script::compile(self.context(), self.new_string(MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_TEST_BODY_SOURCE_CODE.p().cast()), origin.p())).to_local_checked();
            check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
            // Cause the inner function to become compiled before creating the code
            // cache.
            let actual = self.run_global_func(c"f".p());
            check_eq!(
                42,
                Ptr::to(&mut actual.int32_value(self.context())).from_just_move(),
                c"42 == actual->Int32Value(context()).FromJust()"
            );
            cached_data.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache(script.get_unbound_script()));
        }
        i_isolate.compilation_cache().clear();
        // Compile the script for the second time, but don't run the function 'f'.
        {
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            let mut origin = default_origin.as_script_origin();
            let script = Ptr::to(&mut Script::compile(self.context(), self.new_string(MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_TEST_BODY_SOURCE_CODE.p().cast()), origin.p())).to_local_checked();
            check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
            // Age the top-level bytecode so that the Isolate compilation cache will
            // contain only the Script.
            SharedFunctionInfo::ensure_old_for_testing(MergeDeserializedCodeTest::get_shared_function_info(script));
        }
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::object!(
                no_css_scope = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
            );
            invoke_major_gc(i_isolate);
            invoke_major_gc(i_isolate);
        }
        rt::object!(
            deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                self.isolate(),
                make_unique_cached_data(cached_data.data, cached_data.length, BufferPolicy::BufferNotOwned)
            ))
        );
        check!(deserialize_thread.start(), c"deserialize_thread.Start()");
        deserialize_thread.join();
        rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = deserialize_thread.take_task());
        task.source_text_available(self.isolate(), self.new_string(MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_TEST_BODY_SOURCE_CODE.p().cast()), Ptr::to(&mut default_origin.as_script_origin()));
        check!(task.should_merge_with_existing_script(), c"task->ShouldMergeWithExistingScript()");
        // Request block at sync point before background thread reads outer scope
        // info.
        SynchronizationPointSupport::get().request_block_at(
            Ptr::to(&mut rt::scoped(string::with_value(c"BeforeGetOuterScopeInfo".p(), rt::zeroed!(allocator<i8>))).0),
            TimeDelta::from_seconds(10),
        );
        rt::object!(merge_thread = MergeThread::construct(task.get()));
        check!(merge_thread.start(), c"merge_thread.Start()");
        // Wait until background merge is paused at the sync point.
        check!(SynchronizationPointSupport::get().wait_until_blocked(string_view::of(c"BeforeGetOuterScopeInfo"), TimeDelta::from_seconds(10)), c"base::SynchronizationPointSupport::Get()->WaitUntilBlocked( \"BeforeGetOuterScopeInfo\", base::TimeDelta::FromSeconds(10))");
        // While background merge is paused before reading outer scope info, trigger
        // real lazy compilation of 'f' on the main thread.
        let actual = self.run_global_func(c"f".p());
        check_eq!(
            42,
            Ptr::to(&mut actual.int32_value(self.context())).from_just_move(),
            c"42 == actual->Int32Value(context()).FromJust()"
        );
        // Resume the background merge thread.
        check!(
            SynchronizationPointSupport::get().resume(string_view::of(c"BeforeGetOuterScopeInfo")),
            c"base::SynchronizationPointSupport::Get()->Resume( \"BeforeGetOuterScopeInfo\")"
        );
        merge_thread.join();
        // Complete compilation on the main thread.
        rt::scoped!(ScriptCompilerSource, source = ScriptCompilerSource::with_origin(self.new_string(MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_TEST_BODY_SOURCE_CODE.p().cast()), Ptr::to(&mut default_origin.as_script_origin()), cached_data.release(), task.release()));
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.context(),
            source.p(),
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
        let actual = self.run_global_func(c"f".p());
        check_eq!(
            42,
            Ptr::to(&mut actual.int32_value(self.context())).from_just_move(),
            c"42 == actual->Int32Value(context()).FromJust()"
        );
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_merge_that_compiles_lazy_function_with_outer_scope_info_test_test_info()
 {
    *MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeThatCompilesLazyFunctionWithOuterScopeInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1173)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 1173), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 1173), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest>(TestFactoryImpl::<MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest>::new_merge_deserialized_code_test_merge_that_compiles_lazy_function_with_outer_scope_info_test())).0).release().cast())
    };
}

pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_TEST_BODY_SOURCE_CODE: rt::Const<[i8; 146]> = rt::Const::new(rt::chars(b"var outer = function () {\n  var x = 1;\n  var g = function () { return x; };\n  var f = function () { return 42; };\n  return f;\n};\nvar f = outer();"));

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_VTABLE: rt::Const<
    (rt::VTable<MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// POC: Relaxed-store publication of fresh SharedFunctionInfo into
/// Script::infos() read concurrently by BackgroundMergeTask without acquire.
///
/// Writer (main thread): calling an uncompiled outer closure triggers lazy
/// compilation, which for every nested function literal calls
/// Compiler::GetSharedFunctionInfo -> new_shared_function_info_for_literal ->
/// SharedFunctionInfo::set_script. set_script publishes the freshly-allocated
/// SFI into the live cached Script's infos() WeakFixedArray with a relaxed
/// store (fixed-array-inl.h TaggedArrayBase::set -> relaxed_store).
///
/// Reader (background thread): BackgroundMergeTask::begin_merge_in_background
/// iterates the same infos() array and relaxed-loads each slot
/// (compiler.cc:2447), then immediately dereferences the loaded object
/// (has_bytecode_array / scope_info / record_scope_infos at 2466-2504).
///
/// There is no release fence between SFI field initialisation and the infos()
/// pointer store, and no acquire on the infos() load. TSAN reports this as a
/// data race; on ARM/ARM64 the background thread may observe the new pointer
/// before the SFI's field stores are visible.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.merge_background_deserialized_script_with_compilation_cache.set(true);
        V8_FLAGS.lazy_compile_dispatcher.set(false);
        // Source layout (literal-id order):
        //   [0]                toplevel
        //   [1..kPadLiterals]  many padding closures, each with many nested
        //                      literals -> the deserialised cache contains an SFI
        //                      for every one of these slots, so the background
        //                      merge does non-trivial work per slot and takes
        //                      milliseconds to walk the array.
        //   [tail..]           kNumQuick small closures with one nested literal
        //                      each. Calling these on the main thread is fast and
        //                      allocates fresh SFIs into the *high-index* infos()
        //                      slots while the merge loop is still walking towards
        //                      them.
        let num_pad: i32 = 60;
        let pad_inner: i32 = 400;
        let num_quick: i32 = 200;
        rt::scoped!(string, src = string::with_value(c"var pad = [];\n".p(), rt::zeroed!(allocator<i8>)));
        for o in 0..num_pad {
            {
                rt::temp!(t, string);
                to_string(t.p().raw(), o);
                rt::object!(string, t_2 = add_str(c"pad[".p(), t.live()));
                rt::object!(string, t_3 = add_string(t_2, c"] = function(){\n".p()));
                src.add_assign(t_3);
            }
            for j in 0..pad_inner {
                rt::temp!(t, string);
                to_string(t.p().raw(), j);
                rt::object!(string, t_2 = add_str(c"  var g".p(), t.live()));
                rt::object!(string, t_3 = add_string(t_2, c" = function(){return ".p()));
                rt::temp!(t_6, string);
                rt::object!(
                    string,
                    t_5 = add_string_string(t_3, {
                        to_string(t_6.p().raw(), j);
                        t_6.live()
                    })
                );
                rt::object!(string, t_4 = add_string(t_5, c";};\n".p()));
                src.add_assign(t_4);
            }
            src.add_assign_2(c"};\n".p());
        }
        src.add_assign_2(c"var quick = [];\n".p());
        for q in 0..num_quick {
            rt::temp!(t, string);
            to_string(t.p().raw(), q);
            rt::object!(string, t_2 = add_str(c"quick[".p(), t.live()));
            rt::object!(
                string,
                t_3 = add_string(t_2, c"] = function(){ let c=1; var i=function(){return c;}; };\n".p())
            );
            src.add_assign(t_3);
        }
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(scope = IsolateAndContextScope::construct(self.base.base.p()));
        let i_isolate = self.isolate().cast::<isolate::Isolate>();
        rt::scoped!(
            PersistentScriptOrigin,
            default_origin = PersistentScriptOrigin::new(
                self.isolate(),
                Local::from_local(self.new_string(Ptr::new(rt::EMPTY.as_ptr())))
            )
        );
        // 1) Compile, run the toplevel (creates JSFunctions for outers), call every
        // outer so that *all* nested SFIs exist and get serialised into the code
        // cache. A fully-populated cache makes the background merge do non-trivial
        // work for every slot, lengthening the race window.
        {
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            let mut origin = default_origin.as_script_origin();
            let script = Ptr::to(&mut Script::compile(self.context(), self.new_string(src.c_str()), origin.p()))
                .to_local_checked();
            check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
            // Compile all padding + quick closures so the code cache is fully
            // populated; this makes the deserialised new_script have an SFI in every
            // slot, so the background merge does work for every iteration.
            check!(!Ptr::to(&mut Script::compile(self.context(), self.new_string(c"for (var p of pad) p(); for (var q of quick) q();".p()), Ptr::null())).to_local_checked().run(self.context()).is_empty(), c"!Script::Compile( context(), NewString(\"for (var p of pad) p(); for (var q of quick) q();\")) .ToLocalChecked() ->Run(context()) .IsEmpty()");
            cached_data.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache(script.get_unbound_script()));
            // Age every compiled SFI in the live cached Script's infos()
            let i_script = cast::<script::Script, HeapObject, _, Tagged<script::Script>>(
                MergeDeserializedCodeTest::get_shared_function_info(script).script(),
            );
            let old_infos = Handle_2::with_object(i_script.infos(), i_isolate);
            // Age every compiled SFI so its bytecode is flushed on the next GC. This
            // drops the only strong references to the nested SFIs (the outer constant
            // pools), so after GC the nested infos() slots become cleared and
            // subsequent lazy compilation will allocate *fresh* SFIs there.
            let mut k: u32 = 0;
            while k < *Ptr::to(&mut old_infos.ulength()).value_move() {
                let mo = old_infos.get(k);
                let mut ho = TaggedHeapObject::new();
                if mo.get_heap_object_if_weak_weak(ho.p())
                    && is::<
                        HeapObject,
                        _,
                        CastTraitsImpl<SharedFunctionInfo>,
                        CastTraitsSharedFunctionInfo,
                        (),
                        _,
                        CastTraitsSharedFunctionInfo,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(ho)
                {
                    let sfi = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(ho);
                    if sfi.is_compiled() {
                        SharedFunctionInfo::ensure_old_for_testing(sfi);
                    }
                }
                k += 1;
            }
        }
        {
            rt::object!(no_css = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut()));
            invoke_major_gc(i_isolate);
            invoke_major_gc(i_isolate);
        }
        // Pre-fetch the surviving quick JSFunctions so the lazy-compile loop below
        // has minimal overhead between merge_thread.Start() and the first set_script.
        rt::scoped!(VectorFunction, quick_funcs = VectorFunction::with_n(num_quick as usize));
        {
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            let arr = Ptr::to(
                &mut self.context().global().get(self.context(), Local::from_local(self.new_string(c"quick".p()))),
            )
            .to_local_checked()
            .as_();
            for q in 0..num_quick {
                let f = Ptr::to(&mut arr.get_u32(self.context(), q as u32)).to_local_checked();
                check!(f.is_function(), c"f->IsFunction()");
                quick_funcs.index_mut(q as usize).reset_with_isolate(self.isolate(), Ptr::to(&mut f.as_function()));
            }
        }
        // 2) Deserialise the (fully-populated) cache off-thread.
        rt::object!(
            deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                self.isolate(),
                make_unique_cached_data(cached_data.data, cached_data.length, BufferPolicy::BufferNotOwned)
            ))
        );
        check!(deserialize_thread.start(), c"deserialize_thread.Start()");
        deserialize_thread.join();
        rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = deserialize_thread.take_task());
        task.source_text_available(
            self.isolate(),
            self.new_string(src.c_str()),
            Ptr::to(&mut default_origin.as_script_origin()),
        );
        check!(task.should_merge_with_existing_script(), c"task->ShouldMergeWithExistingScript()");
        // 3) RACE: start the background merge, then on the main thread immediately
        // lazy-compile the small `quick` closures.
        //
        // Background: begin_merge_in_background iterates all ~24k infos() slots,
        // relaxed-loading each one (compiler.cc:2447) and dereferencing every weak
        // entry (has_bytecode_array / scope_info / set_scope_info / record_scope_infos at
        // compiler.cc:2466-2504) without any acquire fence or lock.
        //
        // Main thread: each quick[q]() call lazy-compiles the closure body,
        // creating a fresh nested SharedFunctionInfo (published into the live
        // Script's infos() via set_script -> WeakFixedArray::set -> relaxed_store)
        // and installing a fresh ScopeInfo on the existing quick[q] SFI -- both
        // mutate state reachable from old_script->infos() while the background
        // merge is reading and writing the same fields with plain non-atomic
        // accessors (e.g. TaggedField::load at tagged-field-inl.h:234).
        rt::object!(merge_thread = MergeThread::construct(task.get()));
        check!(merge_thread.start(), c"merge_thread.Start()");
        {
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            for q in 0..num_quick {
                Ptr::to(&mut quick_funcs.index_mut(q as usize).get(self.isolate()).call(
                    self.context(),
                    Local::from_local_primitive(undefined(self.isolate())),
                    0,
                    Ptr::null(),
                ))
                .to_local_checked();
            }
        }
        merge_thread.join();
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_DISABLED_CONCURRENT_LAZY_COMPILE_DURING_BACKGROUND_MERGE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_disabled_concurrent_lazy_compile_during_background_merge_test_test_info()
 {
    *MERGE_DESERIALIZED_CODE_TEST_DISABLED_CONCURRENT_LAZY_COMPILE_DURING_BACKGROUND_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"DISABLED_ConcurrentLazyCompileDuringBackgroundMerge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1306)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 1306), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 1306), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest>(TestFactoryImpl::<MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest>::new_merge_deserialized_code_test_disabled_concurrent_lazy_compile_during_background_merge_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MERGE_DESERIALIZED_CODE_TEST_DISABLED_CONCURRENT_LAZY_COMPILE_DURING_BACKGROUND_MERGE_TEST_VTABLE
        ));
        // POC: Relaxed-store publication of fresh SharedFunctionInfo into
        // Script::infos() read concurrently by BackgroundMergeTask without acquire.
        //
        // Writer (main thread): calling an uncompiled outer closure triggers lazy
        // compilation, which for every nested function literal calls
        // Compiler::GetSharedFunctionInfo -> new_shared_function_info_for_literal ->
        // SharedFunctionInfo::set_script. set_script publishes the freshly-allocated
        // SFI into the live cached Script's infos() WeakFixedArray with a relaxed
        // store (fixed-array-inl.h TaggedArrayBase::set -> relaxed_store).
        //
        // Reader (background thread): BackgroundMergeTask::begin_merge_in_background
        // iterates the same infos() array and relaxed-loads each slot
        // (compiler.cc:2447), then immediately dereferences the loaded object
        // (has_bytecode_array / scope_info / record_scope_infos at 2466-2504).
        //
        // There is no release fence between SFI field initialisation and the infos()
        // pointer store, and no acquire on the infos() load. TSAN reports this as a
        // data race; on ARM/ARM64 the background thread may observe the new pointer
        // before the SFI's field stores are visible.
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_DISABLED_CONCURRENT_LAZY_COMPILE_DURING_BACKGROUND_MERGE_TEST_VTABLE:
    rt::Const<(rt::VTable<MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.merge_background_deserialized_script_with_compilation_cache.set(true);
        let simultaneous_scripts: i32 = 10;
        rt::scoped!(VectorCachedData, cached_data = VectorCachedData::new());
        rt::object!(scope = IsolateAndContextScope::construct(self.base.base.p()));
        let i_isolate = self.isolate().cast::<isolate::Isolate>();
        rt::scoped!(
            PersistentScriptOrigin,
            default_origin = PersistentScriptOrigin::new(
                self.isolate(),
                Local::from_local(self.new_string(Ptr::new(rt::EMPTY.as_ptr())))
            )
        );
        // Compile the script for the first time to produce code cache data.
        {
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            let mut origin = default_origin.as_script_origin();
            let script =
                Ptr::to(&mut Script::compile(self.context(), self.new_string(SOURCE_CODE.p().cast()), origin.p()))
                    .to_local_checked();
            check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
            // Create a bunch of copies of the code cache data.
            for _ in 0..simultaneous_scripts {
                cached_data.emplace_back_with_arg_3::<Ptr<CachedData>, _>(Ptr::to(
                    &mut ScriptCompiler::create_code_cache(script.get_unbound_script()),
                ));
            }
            // Age the top-level bytecode so that the Isolate compilation cache will
            // contain only the Script.
            SharedFunctionInfo::ensure_old_for_testing(MergeDeserializedCodeTest::get_shared_function_info(script));
        }
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
            );
            invoke_major_gc(i_isolate);
            // A second round of GC is necessary in case incremental marking had already
            // started before the bytecode was aged.
            invoke_major_gc(i_isolate);
        }
        // Start several background deserializations.
        rt::scoped!(VectorDeserializeThread, deserialize_threads = VectorDeserializeThread::new());
        for i in 0..simultaneous_scripts {
            deserialize_threads.push_back(Ptr::to(
                &mut rt::scoped(make_unique_deserialize_thread(ScriptCompiler::start_consuming_code_cache(
                    self.isolate(),
                    make_unique_cached_data(
                        cached_data.index_mut(i as usize).data,
                        cached_data.index_mut(i as usize).length,
                        BufferPolicy::BufferNotOwned,
                    ),
                )))
                .0,
            ));
        }
        for i in 0..simultaneous_scripts {
            check!(deserialize_threads.index_mut(i as usize).start(), c"deserialize_threads[i]->Start()");
        }
        for i in 0..simultaneous_scripts {
            deserialize_threads.index_mut(i as usize).join();
        }
        // Start background merges for all of those simultaneous scripts.
        rt::scoped!(VectorConsumeCodeCacheTask, tasks = VectorConsumeCodeCacheTask::new());
        rt::scoped!(VectorMergeThread, merge_threads = VectorMergeThread::new());
        for i in 0..simultaneous_scripts {
            tasks.push_back(Ptr::to(&mut rt::scoped(deserialize_threads.index_mut(i as usize).take_task()).0));
            tasks.index_mut(i as usize).source_text_available(
                self.isolate(),
                self.new_string(SOURCE_CODE.p().cast()),
                Ptr::to(&mut default_origin.as_script_origin()),
            );
            check!(
                tasks.index_mut(i as usize).should_merge_with_existing_script(),
                c"tasks[i]->ShouldMergeWithExistingScript()"
            );
            merge_threads
                .push_back(Ptr::to(&mut rt::scoped(make_unique_merge_thread(tasks.index_mut(i as usize).get())).0));
        }
        for i in 0..simultaneous_scripts {
            check!(merge_threads.index_mut(i as usize).start(), c"merge_threads[i]->Start()");
        }
        for i in 0..simultaneous_scripts {
            merge_threads.index_mut(i as usize).join();
        }
        // Complete compilation of each script on the main thread. The first one will
        // actually finish its merge; the others will abandon their in-progress merges
        // and instead use the result from the first script since it will be in the
        // Isolate compilation cache.
        let mut first_script_sfi = Handle_2::<SharedFunctionInfo>::new();
        for i in 0..simultaneous_scripts {
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    self.new_string(SOURCE_CODE.p().cast()),
                    Ptr::to(&mut default_origin.as_script_origin()),
                    cached_data.index_mut(i as usize).release(),
                    tasks.index_mut(i as usize).release()
                )
            );
            let script = Ptr::to(&mut ScriptCompiler::compile(
                self.context(),
                source.p(),
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            if i == 0 {
                first_script_sfi = handle::<_, Handle_2<SharedFunctionInfo>>(
                    MergeDeserializedCodeTest::get_shared_function_info(script),
                    i_isolate,
                );
            } else {
                check_eq_5!(
                    first_script_sfi.deref(),
                    MergeDeserializedCodeTest::get_shared_function_info(script),
                    c"*first_script_sfi == GetSharedFunctionInfo(script)"
                );
            }
            check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
        }
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_STARTS_BUT_DOES_NOT_FINISH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_merge_that_starts_but_does_not_finish_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_STARTS_BUT_DOES_NOT_FINISH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeThatStartsButDoesNotFinish".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1457)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 1457), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 1457), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest>(TestFactoryImpl::<MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest>::new_merge_deserialized_code_test_merge_that_starts_but_does_not_finish_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_STARTS_BUT_DOES_NOT_FINISH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_STARTS_BUT_DOES_NOT_FINISH_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.merge_background_deserialized_script_with_compilation_cache.set(true);
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(scope = IsolateAndContextScope::construct(self.base.base.p()));
        let i_isolate = self.isolate().cast::<isolate::Isolate>();
        rt::scoped!(
            PersistentScriptOrigin,
            default_origin = PersistentScriptOrigin::new(
                self.isolate(),
                Local::from_local(self.new_string(c"http://example.com/test.js".p()))
            )
        );
        // Setup: define `await` and `top` in global scope for classic script parse.
        {
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            let setup = Ptr::to(&mut Script::compile(
                self.context(),
                self.new_string(c"var await = 6; globalThis.top = globalThis;".p()),
                Ptr::null(),
            ))
            .to_local_checked();
            check!(!setup.run(self.context()).is_empty(), c"!setup->Run(context()).IsEmpty()");
        }
        // Step 1: Compile and run as a classic script, populating the Isolate
        // compilation cache and retaining catch-block closures in globalThis.__keep.
        // Also compile as a module with the same resource name and create a module
        // code cache, then age and flush the classic script's top-level bytecode.
        {
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            let mut classic_origin = default_origin.as_script_origin();
            let script = Ptr::to(&mut Script::compile(
                self.context(),
                self.new_string(POLYGLOT_SOURCE.p().cast()),
                classic_origin.p(),
            ))
            .to_local_checked();
            check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
            rt::local!(
                module_origin = ScriptOrigin::construct(
                    Local::from_local(self.new_string(c"http://example.com/test.js".p())),
                    0,
                    0,
                    false,
                    -1,
                    Local::new(),
                    false,
                    false,
                    /* is_module= */ true,
                    Local::new()
                )
            );
            rt::scoped!(
                ScriptCompilerSource,
                module_source = ScriptCompilerSource::with_origin(
                    self.new_string(POLYGLOT_SOURCE.p().cast()),
                    module_origin,
                    Ptr::null(),
                    Ptr::null()
                )
            );
            let module = Ptr::to(&mut ScriptCompiler::compile_module(
                self.isolate(),
                module_source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            cached_data.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache_unbound_module_script(
                module.get_unbound_module_script(),
            ));
            SharedFunctionInfo::ensure_old_for_testing(MergeDeserializedCodeTest::get_shared_function_info(script));
        }
        // Step 2: Flush the classic script's top-level bytecode via major GC.
        {
            rt::object!(
                no_css_scope = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
            );
            invoke_major_gc(i_isolate);
            invoke_major_gc(i_isolate);
        }
        // Step 3a: Start off-thread consumption of the MODULE code cache, then notify
        // source_text_available with the CLASSIC ScriptOrigin after Run() completes.
        {
            rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, task_cached_data = make_unique_cached_data(cached_data.data, cached_data.length, BufferPolicy::BufferNotOwned));
            rt::object!(
                deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                    self.isolate(),
                    make_unique_cached_data(cached_data.data, cached_data.length, BufferPolicy::BufferNotOwned)
                ))
            );
            check!(deserialize_thread.start(), c"deserialize_thread.Start()");
            deserialize_thread.join();
            rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = deserialize_thread.take_task());
            task.source_text_available(
                self.isolate(),
                self.new_string(POLYGLOT_SOURCE.p().cast()),
                Ptr::to(&mut default_origin.as_script_origin()),
            );
            check!(!task.should_merge_with_existing_script(), c"!task->ShouldMergeWithExistingScript()");
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    self.new_string(POLYGLOT_SOURCE.p().cast()),
                    Ptr::to(&mut default_origin.as_script_origin()),
                    task_cached_data.release(),
                    task.release()
                )
            );
            let script = Ptr::to(&mut ScriptCompiler::compile(
                self.context(),
                source.p(),
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            check!(!script.base.is_empty(), c"!script.IsEmpty()");
            check!(source.get_cached_data().rejected, c"source.GetCachedData()->rejected");
            // Age and flush the recompiled classic script's top-level bytecode again so
            // Step 3b also sees a flushed Script in the Isolate compilation cache.
            SharedFunctionInfo::ensure_old_for_testing(MergeDeserializedCodeTest::get_shared_function_info(script));
        }
        {
            rt::object!(
                no_css_scope = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
            );
            invoke_major_gc(i_isolate);
            invoke_major_gc(i_isolate);
        }
        // Step 3b: Also test calling source_text_available on the main thread BEFORE
        // Run() executes on the background thread.
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, task_cached_data = make_unique_cached_data(cached_data.data, cached_data.length, BufferPolicy::BufferNotOwned));
        rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::with_ptr(ScriptCompiler::start_consuming_code_cache(self.isolate(), make_unique_cached_data(cached_data.data, cached_data.length, BufferPolicy::BufferNotOwned))));
        task.source_text_available(
            self.isolate(),
            self.new_string(POLYGLOT_SOURCE.p().cast()),
            Ptr::to(&mut default_origin.as_script_origin()),
        );
        rt::object!(deserialize_thread = DeserializeThread::construct(task.release()));
        check!(deserialize_thread.start(), c"deserialize_thread.Start()");
        deserialize_thread.join();
        task.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(deserialize_thread.take_task()).0));
        check!(!task.should_merge_with_existing_script(), c"!task->ShouldMergeWithExistingScript()");
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                self.new_string(POLYGLOT_SOURCE.p().cast()),
                Ptr::to(&mut default_origin.as_script_origin()),
                task_cached_data.release(),
                task.release()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.context(),
            source.p(),
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(!script.base.is_empty(), c"!script.IsEmpty()");
        check!(source.get_cached_data().rejected, c"source.GetCachedData()->rejected");
        let run_kept = Ptr::to(&mut Script::compile(
            self.context(),
            self.new_string(c"for (const f of globalThis.__keep) f();".p()),
            Ptr::null(),
        ))
        .to_local_checked();
        check!(!run_kept.run(self.context()).is_empty(), c"!run_kept->Run(context()).IsEmpty()");
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MODULE_CACHE_CLASSIC_SCRIPT_MISMATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_module_cache_classic_script_mismatch_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MODULE_CACHE_CLASSIC_SCRIPT_MISMATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"ModuleCacheClassicScriptMismatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1551)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 1551), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 1551), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest>(TestFactoryImpl::<MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest>::new_merge_deserialized_code_test_module_cache_classic_script_mismatch_test())).0).release().cast())
    };
}

pub static POLYGLOT_SOURCE: rt::Const<[i8; 320]> = rt::Const::new(rt::chars(b"let L0 = 1;\nvar z, o;\nfunction g() { throw 1; }\nfunction K(a, b) { var t = globalThis.top; (t.__keep = t.__keep || []).push(a, b); }\nz = await /1; function lazyOuter() { function inner() {} } { try { g() } catch /* 1, o = { a: function () {}, 'NAMENAMENAMENAME' //*/\n(e) { K(() => e, function later() { return e }) } }\n"));

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MERGE_DESERIALIZED_CODE_TEST_MODULE_CACHE_CLASSIC_SCRIPT_MISMATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MODULE_CACHE_CLASSIC_SCRIPT_MISMATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Regression test for crbug.com/589815794:
/// Serializer::ObjectSerializer::visit_pointers must not coalesce ReadOnlySpace
/// slots into output_raw_data runs, because BackgroundMergeTask can concurrently
/// overwrite ScopeInfo::inferred_function_name with a mutable heap string
/// between visit_pointers and output_raw_data's put_raw, leaving a raw dangling
/// compressed heap pointer in the serialized code cache.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
rt::derives!(MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest, base: MergeDeserializedCodeTest);

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            merge_scope = FlagScope::<bool>::construct(
                V8_FLAGS.p().merge_background_deserialized_script_with_compilation_cache.p(),
                true
            )
        );
        rt::object!(lazy_scope = FlagScope::<bool>::construct(V8_FLAGS.p().lazy.p(), true));
        rt::object!(flush_scope = FlagScope::<bool>::construct(V8_FLAGS.p().flush_bytecode.p(), true));
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, raced_cache = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        {
            rt::object!(scope = IsolateAndContextScope::construct(self.base.base.p()));
            let i_isolate = self.isolate().cast::<isolate::Isolate>();
            rt::scoped!(
                PersistentScriptOrigin,
                default_origin = PersistentScriptOrigin::new(
                    self.isolate(),
                    Local::from_local(self.new_string(c"http://example.com/race.js".p()))
                )
            );
            rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, heap_name_cache = unique_ptr::<CachedData, default_delete<CachedData>>::new());
            // 1. Flush G's eagerly-compiled bytecode and recompile G lazily so
            // Parser::do_parse_function pushes "G" as enclosing name, giving copyWithin a
            // mutable heap-allocated inferred name ("G.copyWithin") in the code cache.
            {
                let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
                let mut origin = default_origin.as_script_origin();
                let script = Ptr::to(&mut Script::compile(
                    self.context(),
                    self.new_string(TEST_BODY_SOURCE.p().cast()),
                    origin.p(),
                ))
                .to_local_checked();
                check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
                let g_val = Ptr::to(
                    &mut self.context().global().get(self.context(), Local::from_local(self.new_string(c"G".p()))),
                )
                .to_local_checked();
                check!(g_val.is_function(), c"g_val->IsFunction()");
                SharedFunctionInfo::ensure_old_for_testing(MergeDeserializedCodeTest::get_shared_function_info(
                    g_val.as_function(),
                ));
                {
                    rt::object!(
                        no_css = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
                    );
                    invoke_major_gc(i_isolate);
                    invoke_major_gc(i_isolate);
                }
                let inner_val = self.run_global_func(c"G".p());
                check!(inner_val.is_function(), c"inner_val->IsFunction()");
                let inner_fn = inner_val.as_function();
                check!(
                    !inner_fn
                        .call(self.context(), Local::from_local_primitive(undefined(self.isolate())), 0, Ptr::null())
                        .is_empty(),
                    c"!inner_fn->Call(context(), Undefined(isolate()), 0, nullptr) .IsEmpty()"
                );
                let inner_sfi = MergeDeserializedCodeTest::get_shared_function_info(inner_fn);
                check!(inner_sfi.has_scope_info(), c"inner_sfi->HasScopeInfo()");
                check!(
                    inner_sfi.scope_info().has_inferred_function_name(),
                    c"inner_sfi->scope_info()->HasInferredFunctionName()"
                );
                let inferred =
                    TaggedObject::from_tagged_impl(inner_sfi.scope_info().inferred_function_name().base.base);
                check!(is_string(inferred), c"i::IsString(inferred)");
                check!(
                    !HeapLayout::in_read_only_space(cast::<HeapObject, Object, _, _>(inferred)),
                    c"!i::HeapLayout::InReadOnlySpace(i::Cast<i::HeapObject>(inferred))"
                );
                heap_name_cache.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache(script.get_unbound_script()));
            }
            i_isolate.compilation_cache().clear();
            // 2. Compile the same script fresh so G is eagerly parsed without pushing
            // "G" as enclosing name, leaving copyWithin's
            // ScopeInfo::inferred_function_name as the non-root ReadOnlySpace string
            // "copyWithin".
            rt::scoped!(Global<Function>, kept_inner_fn = Global::<Function>::new());
            {
                let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
                let mut origin = default_origin.as_script_origin();
                let script = Ptr::to(&mut Script::compile(
                    self.context(),
                    self.new_string(TEST_BODY_SOURCE.p().cast()),
                    origin.p(),
                ))
                .to_local_checked();
                check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
                let inner_val = self.run_global_func(c"G".p());
                check!(inner_val.is_function(), c"inner_val->IsFunction()");
                let inner_fn = inner_val.as_function();
                check!(
                    !inner_fn
                        .call(self.context(), Local::from_local_primitive(undefined(self.isolate())), 0, Ptr::null())
                        .is_empty(),
                    c"!inner_fn->Call(context(), Undefined(isolate()), 0, nullptr) .IsEmpty()"
                );
                kept_inner_fn.reset_with_isolate(self.isolate(), inner_fn.p());
                let inner_sfi = MergeDeserializedCodeTest::get_shared_function_info(inner_fn);
                check!(inner_sfi.has_scope_info(), c"inner_sfi->HasScopeInfo()");
                check!(
                    inner_sfi.scope_info().has_inferred_function_name(),
                    c"inner_sfi->scope_info()->HasInferredFunctionName()"
                );
                let inferred =
                    TaggedObject::from_tagged_impl(inner_sfi.scope_info().inferred_function_name().base.base);
                check!(is_string(inferred), c"i::IsString(inferred)");
                check!(
                    HeapLayout::in_read_only_space(cast::<HeapObject, Object, _, _>(inferred)),
                    c"i::HeapLayout::InReadOnlySpace(i::Cast<i::HeapObject>(inferred))"
                );
                // Age all compiled SFIs so top-level and o.copyWithin flush bytecode
                // while o.copyWithin retains its ScopeInfo (and old_script stays in the
                // compilation cache).
                let old_script = cast::<script::Script, HeapObject, _, Tagged<script::Script>>(
                    MergeDeserializedCodeTest::get_shared_function_info(script).script(),
                );
                let mut k: u32 = 0;
                while k < *Ptr::to(&mut old_script.infos().ulength()).value_move() {
                    let mut ho = TaggedHeapObject::new();
                    if old_script.infos().get(k).get_heap_object_if_weak_weak(ho.p())
                        && is::<
                            HeapObject,
                            _,
                            CastTraitsImpl<SharedFunctionInfo>,
                            CastTraitsSharedFunctionInfo,
                            (),
                            _,
                            CastTraitsSharedFunctionInfo,
                            (),
                            _,
                            _,
                            _,
                            _,
                        >(ho)
                    {
                        let sfi = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(ho);
                        if sfi.is_compiled() {
                            SharedFunctionInfo::ensure_old_for_testing(sfi);
                        }
                    }
                    k += 1;
                }
            }
            {
                rt::object!(no_css = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut()));
                invoke_major_gc(i_isolate);
                invoke_major_gc(i_isolate);
            }
            // 3. Start background code-cache deserialization and set up the merge task
            // against old_script (whose top-level SFI is flushed).
            rt::object!(
                deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                    self.isolate(),
                    make_unique_cached_data(heap_name_cache.data, heap_name_cache.length, BufferPolicy::BufferNotOwned)
                ))
            );
            check!(deserialize_thread.start(), c"deserialize_thread.Start()");
            deserialize_thread.join();
            rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = deserialize_thread.take_task());
            task.source_text_available(
                self.isolate(),
                self.new_string(TEST_BODY_SOURCE.p().cast()),
                Ptr::to(&mut default_origin.as_script_origin()),
            );
            check!(task.should_merge_with_existing_script(), c"task->ShouldMergeWithExistingScript()");
            // 4. Recompile top-level and G on old_script so CreateCodeCache will
            // serialize old_script -> G -> o.copyWithin's SFI -> ScopeInfo, while
            // o.copyWithin itself remains uncompiled with its ReadOnlySpace
            // inferred_function_name.
            rt::scoped!(Global<UnboundScript>, script_for_cache = Global::<UnboundScript>::new());
            {
                let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
                let mut origin = default_origin.as_script_origin();
                let script = Ptr::to(&mut Script::compile(
                    self.context(),
                    self.new_string(TEST_BODY_SOURCE.p().cast()),
                    origin.p(),
                ))
                .to_local_checked();
                check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
                let inner_val = self.run_global_func(c"G".p());
                check!(inner_val.is_function(), c"inner_val->IsFunction()");
                script_for_cache.reset_with_isolate(self.isolate(), Ptr::to(&mut script.get_unbound_script()));
                let inner_sfi = MergeDeserializedCodeTest::get_shared_function_info(kept_inner_fn.get(self.isolate()));
                check!(!inner_sfi.has_bytecode_array(), c"!inner_sfi->HasBytecodeArray()");
                check!(inner_sfi.has_scope_info(), c"inner_sfi->HasScopeInfo()");
                check!(HeapLayout::in_read_only_space(cast::<HeapObject, Union<crate::src::objects::string::String, Undefined>, _, _>(inner_sfi.scope_info().inferred_function_name())), c"i::HeapLayout::InReadOnlySpace(i::Cast<i::HeapObject>( inner_sfi->scope_info()->inferred_function_name()))");
            }
            // 5. Run CreateCodeCache on the main thread while pausing right before
            // output_raw_data copies ScopeInfo raw bytes, and execute the background
            // merge (which mutates ScopeInfo::inferred_function_name to the heap string
            // "G.copyWithin") during that pause.
            {
                rt::object!(manual_gc_scope = ManualGCScope::construct(i_isolate));
                rt::object!(armed = Semaphore::construct(0));
                rt::object!(merge_thread = RaceMergeThread::construct(task.get(), armed));
                check!(merge_thread.start(), c"merge_thread.Start()");
                armed.wait();
                {
                    let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
                    raced_cache.reset::<(), (), (), ()>(ScriptCompiler::create_code_cache(
                        script_for_cache.get(self.isolate()),
                    ));
                }
                merge_thread.join();
            }
            // Verify the background merge actually overwrote inferred_function_name
            // with the mutable heap string "G.copyWithin".
            {
                let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
                let inner_sfi = MergeDeserializedCodeTest::get_shared_function_info(kept_inner_fn.get(self.isolate()));
                let inferred =
                    TaggedObject::from_tagged_impl(inner_sfi.scope_info().inferred_function_name().base.base);
                check!(is_string(inferred), c"i::IsString(inferred)");
                check!(
                    !HeapLayout::in_read_only_space(cast::<HeapObject, Object, _, _>(inferred)),
                    c"!i::HeapLayout::InReadOnlySpace(i::Cast<i::HeapObject>(inferred))"
                );
            }
            check_not_null!(raced_cache.get(), c"(raced_cache.get()) != nullptr");
        }
        // 6. Isolate 1 (and its heap string "G.copyWithin") is now disposed.
        // Deserialize raced_cache in a fresh Isolate 2 and verify ScopeInfo is
        // valid and passes heap verification.
        rt::object!(scope = IsolateAndContextScope::construct(self.base.base.p()));
        let i_isolate = self.isolate().cast::<isolate::Isolate>();
        // Match the GC flags active during create_code_cache so the code-cache flag
        // hash check succeeds.
        rt::object!(manual_gc_scope = ManualGCScope::construct(i_isolate));
        rt::scoped!(
            PersistentScriptOrigin,
            default_origin = PersistentScriptOrigin::new(
                self.isolate(),
                Local::from_local(self.new_string(c"http://example.com/race.js".p()))
            )
        );
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                self.new_string(TEST_BODY_SOURCE.p().cast()),
                Ptr::to(&mut default_origin.as_script_origin()),
                raced_cache.release(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.context(),
            source.p(),
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(!source.get_cached_data().rejected, c"!source.GetCachedData()->rejected");
        check!(!script.run(self.context()).is_empty(), c"!script->Run(context()).IsEmpty()");
        let inner_val = self.run_global_func(c"G".p());
        check!(inner_val.is_function(), c"inner_val->IsFunction()");
        let inner_fn = inner_val.as_function();
        let inner_sfi = MergeDeserializedCodeTest::get_shared_function_info(inner_fn);
        check!(inner_sfi.has_scope_info(), c"inner_sfi->HasScopeInfo()");
        check!(
            inner_sfi.scope_info().has_inferred_function_name(),
            c"inner_sfi->scope_info()->HasInferredFunctionName()"
        );
        let inferred = TaggedObject::from_tagged_impl(inner_sfi.scope_info().inferred_function_name().base.base);
        check!(is_string(inferred), c"i::IsString(inferred)");
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
            name_cstr =
                cast::<crate::src::objects::string::String, Object, _, Tagged<crate::src::objects::string::String>>(
                    inferred
                )
                .to_c_string(Ptr::null())
        );
        let name_view = string_view::from_value(name_cstr.get());
        check!(
            eq(name_view, string_view::of(c"G.copyWithin")) || eq(name_view, string_view::of(c"copyWithin")),
            c"name_view == \"G.copyWithin\" || name_view == \"copyWithin\""
        );
        let stack_val = Ptr::to(&mut inner_fn.call(
            self.context(),
            Local::from_local_primitive(undefined(self.isolate())),
            0,
            Ptr::null(),
        ))
        .to_local_checked();
        check!(stack_val.is_string(), c"stack_val->IsString()");
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_CONCURRENT_SCOPE_INFO_MUTATION_DURING_CODE_CACHE_SERIALIZATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_concurrent_scope_info_mutation_during_code_cache_serialization_test_test_info()
 {
    *MERGE_DESERIALIZED_CODE_TEST_CONCURRENT_SCOPE_INFO_MUTATION_DURING_CODE_CACHE_SERIALIZATION_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MergeDeserializedCodeTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentScopeInfoMutationDuringCodeCacheSerialization".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/deserialize-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1702)).0), get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 1702), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".p(), 1702), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest>(TestFactoryImpl::<MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest>::new_merge_deserialized_code_test_concurrent_scope_info_mutation_during_code_cache_serialization_test())).0).release().cast())
    };
}

pub static TEST_BODY_SOURCE: rt::Const<[i8; 189]> = rt::Const::new(rt::chars(b"var G;\n(function setG(fn) { G = fn; })(\n  (function G() {\n    return {\n      copyWithin: function() {\n        eval('');\n        return new Error().stack;\n      }\n    }.copyWithin;\n  })\n);\n"));

/// 5. Run CreateCodeCache on the main thread while pausing right before
/// output_raw_data copies ScopeInfo raw bytes, and execute the background
/// merge (which mutates ScopeInfo::inferred_function_name to the heap string
/// "G.copyWithin") during that pause.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RaceMergeThread {
    pub base: Thread,
    pub task: Ptr<ConsumeCodeCacheTask>,
    pub armed: Ptr<Semaphore>,
}

rt::derives!(RaceMergeThread, base: Thread);

impl RaceMergeThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, task: Ptr<ConsumeCodeCacheTask>, armed: Ptr<Semaphore>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"RaceMergeThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(RACE_MERGE_THREAD_VTABLE));
        self.m().task = task;
        self.m().armed = armed;
    }

    #[inline]
    pub unsafe fn run(&self) {
        SynchronizationPointSupport::get().request_block_at(
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"SerializerOutputRawDataScopeInfo".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
            TimeDelta::from_seconds(10),
        );
        self.armed.signal();
        check!(SynchronizationPointSupport::get().wait_until_blocked(string_view::of(c"SerializerOutputRawDataScopeInfo"), TimeDelta::from_seconds(10)), c"base::SynchronizationPointSupport::Get()->WaitUntilBlocked( \"SerializerOutputRawDataScopeInfo\", base::TimeDelta::FromSeconds(10))");
        self.task.merge_with_existing_script();
        check!(
            SynchronizationPointSupport::get().resume(string_view::of(c"SerializerOutputRawDataScopeInfo")),
            c"base::SynchronizationPointSupport::Get()->Resume( \"SerializerOutputRawDataScopeInfo\")"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RaceMergeThreadVtable {
    pub destroy: unsafe fn(*mut RaceMergeThread),
    pub delete: unsafe fn(*mut RaceMergeThread),
    pub run: unsafe fn(*mut RaceMergeThread),
    pub notify_started_and_dispatch: unsafe fn(*mut RaceMergeThread),
    pub dispatch: unsafe fn(*mut RaceMergeThread),
}

impl rt::Destroy for RaceMergeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut RaceMergeThread) { RaceMergeThread::destroy(&*this) }
}

pub static RACE_MERGE_THREAD_VTABLE: rt::Const<(rt::VTable<RaceMergeThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RaceMergeThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MergeDeserializedCodeTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MERGE_DESERIALIZED_CODE_TEST_CONCURRENT_SCOPE_INFO_MUTATION_DURING_CODE_CACHE_SERIALIZATION_TEST_VTABLE
        ));
        // Regression test for crbug.com/589815794:
        // Serializer::ObjectSerializer::visit_pointers must not coalesce ReadOnlySpace
        // slots into output_raw_data runs, because BackgroundMergeTask can concurrently
        // overwrite ScopeInfo::inferred_function_name with a mutable heap string
        // between visit_pointers and output_raw_data's put_raw, leaving a raw dangling
        // compressed heap pointer in the serialized code cache.
    }

    #[inline]
    pub unsafe fn destroy(&self) { MergeDeserializedCodeTest::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_CONCURRENT_SCOPE_INFO_MUTATION_DURING_CODE_CACHE_SERIALIZATION_TEST_VTABLE:
    rt::Const<(rt::VTable<MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));
