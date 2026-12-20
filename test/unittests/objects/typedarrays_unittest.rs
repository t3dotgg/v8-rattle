// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/typedarrays-unittest.cc

use crate::include::v8_array_buffer::{ArrayBufferAllocator, ArrayBufferView};
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{CreateParams, Isolate};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrArrayBufferAllocator, UniquePtrTypedArraysTestCopyContentsArrayTest,
    UniquePtrTypedArraysTestCopyContentsTypedArrayTest, UniquePtrTypedArraysTestCopyContentsViewTest,
    UniquePtrTypedArraysUninitializedTestSpeciesConstructorAccessorTest,
    UniquePtrTypedArraysUninitializedTestSpeciesConstructorTest,
    UniquePtrTypedArraysUninitializedTestSpeciesModifiedTest,
    UniquePtrTypedArraysUninitializedTestSpeciesParentConstructorTest,
    UniquePtrTypedArraysUninitializedTestSpeciesProtoTest, allocator, make_unique,
};
use crate::lib::string::{add_move_str, add_str, basic_string};
use crate::src::base::logging::{check, check_eq_3, check_eq_4, v8_fatal};
use crate::src::execution::isolate;
use crate::src::execution::protectors::Protectors;
use crate::test_::unittests::copies::src::base::logging::{cmp_eq_impl_u8, cmp_eq_impl_value};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_platform_with_default_platform_mixin, get_type_id_typed_arrays_test,
};
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithDefaultPlatformMixinVtable,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl TypedArraysTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const TYPED_ARRAYS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }

    #[inline]
    pub unsafe fn test_array_buffer_view_contents(this: *mut Self, should_use_buffer: bool) {
        let obj_a = Local::<Object>::cast(MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"a".as_ptr(),
            )),
        )));
        check!(
            Value::is_array_buffer_view(Local::<Object>::arrow(&raw const obj_a) as *const Value),
            c"obj_a->IsArrayBufferView()"
        );
        let array_buffer_view = Local::<ArrayBufferView>::cast_object(obj_a);
        check_eq_4!(
            ArrayBufferView::has_buffer(Local::<ArrayBufferView>::arrow(&raw const array_buffer_view)),
            should_use_buffer,
            c"array_buffer_view->HasBuffer() == should_use_buffer"
        );
        let mut contents: [u8; 4] = [23, 23, 23, 23];
        check_eq_3!(
            size_of::<[u8; 4]>(),
            ArrayBufferView::copy_contents(
                Local::<ArrayBufferView>::arrow(&raw const array_buffer_view),
                &raw mut contents as *mut rt::c_void,
                size_of::<[u8; 4]>()
            ),
            c"sizeof(contents) == array_buffer_view->CopyContents(contents, sizeof(contents))"
        );
        check_eq_4!(
            ArrayBufferView::has_buffer(Local::<ArrayBufferView>::arrow(&raw const array_buffer_view)),
            should_use_buffer,
            c"array_buffer_view->HasBuffer() == should_use_buffer"
        );
        for i in 0..size_of::<[u8; 4]>() {
            let _cmp = cmp_eq_impl_u8(i, *(&raw mut contents as *mut u8).add(i));
            rt::check!(_cmp, v8_fatal, c"i == contents[i]");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTestVtable {
    pub destroy: unsafe fn(*mut TypedArraysTest),
    pub delete: unsafe fn(*mut TypedArraysTest),
    pub set_up: unsafe fn(*mut TypedArraysTest),
    pub tear_down: unsafe fn(*mut TypedArraysTest),
    pub test_body: unsafe fn(*mut TypedArraysTest),
    pub setup: unsafe fn(*mut TypedArraysTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_ARRAYS_TEST_VTABLE: rt::Const<(rt::VTable<TypedArraysTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysTestVtable {
        destroy: TypedArraysTest::destroy,
        delete: |p0| unsafe {
            TypedArraysTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn compile_run(isolate: *mut Isolate, context: Local<Context>, source: *const i8) -> Local<Value> {
    let source_str =
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1));
    let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        context,
        source_str,
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script), context))
}

pub unsafe fn test_species_protector(code: *mut i8, invalidates_species_protector: bool) {
    rt::scoped!(
        UniquePtrArrayBufferAllocator,
        allocator = UniquePtrArrayBufferAllocator::with_p(ArrayBufferAllocator::new_default_allocator())
    );
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = allocator.get();
    rt::local!(typed_array_constructors, [basic_string<i8>; 12]);
    <basic_string<i8>>::construct_with_s(
        typed_array_constructors as *mut basic_string<i8>,
        c"Uint8Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    <basic_string<i8>>::construct_with_s(
        (typed_array_constructors as *mut basic_string<i8>).add(1),
        c"Int8Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    <basic_string<i8>>::construct_with_s(
        (typed_array_constructors as *mut basic_string<i8>).add(2),
        c"Uint16Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    <basic_string<i8>>::construct_with_s(
        (typed_array_constructors as *mut basic_string<i8>).add(3),
        c"Int16Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    <basic_string<i8>>::construct_with_s(
        (typed_array_constructors as *mut basic_string<i8>).add(4),
        c"Uint32Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    <basic_string<i8>>::construct_with_s(
        (typed_array_constructors as *mut basic_string<i8>).add(5),
        c"Int32Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    <basic_string<i8>>::construct_with_s(
        (typed_array_constructors as *mut basic_string<i8>).add(6),
        c"BigUint64Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    <basic_string<i8>>::construct_with_s(
        (typed_array_constructors as *mut basic_string<i8>).add(7),
        c"BigInt64Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    <basic_string<i8>>::construct_with_s(
        (typed_array_constructors as *mut basic_string<i8>).add(8),
        c"Uint8ClampedArray".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    <basic_string<i8>>::construct_with_s(
        (typed_array_constructors as *mut basic_string<i8>).add(9),
        c"Float32Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    <basic_string<i8>>::construct_with_s(
        (typed_array_constructors as *mut basic_string<i8>).add(10),
        c"Float64Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    <basic_string<i8>>::construct_with_s(
        (typed_array_constructors as *mut basic_string<i8>).add(11),
        c"Float16Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    let _typed_array_constructors = rt::guard(typed_array_constructors);
    for constructor in rt::each_in(typed_array_constructors) {
        let isolate = Isolate::make(create_params);
        Isolate::enter(isolate);
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let context = Context::make(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            rt::object!(try_catch = TryCatch::construct(isolate));
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"let x = new ".as_ptr(), constructor);
                        t.live()
                    },
                    c"();".as_ptr(),
                );
                compile_run(isolate, context, <basic_string<i8>>::c_str(t_2.live()));
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"let constructor = ".as_ptr(), constructor);
                        t.live()
                    },
                    c";".as_ptr(),
                );
                compile_run(isolate, context, <basic_string<i8>>::c_str(t_2.live()));
            }
            let constructor_obj = compile_run(isolate, context, <basic_string<i8>>::c_str(constructor));
            let _cmp = cmp_eq_impl_value(
                &raw const constructor_obj,
                &compile_run(isolate, context, c"x.slice().constructor".as_ptr()),
            );
            rt::check!(_cmp, v8_fatal, c"constructor_obj == CompileRun(isolate, context, \"x.slice().constructor\")");
            let _cmp = cmp_eq_impl_value(
                &raw const constructor_obj,
                &compile_run(isolate, context, c"x.subarray().constructor".as_ptr()),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"constructor_obj == CompileRun(isolate, context, \"x.subarray().constructor\")"
            );
            let _cmp = cmp_eq_impl_value(
                &raw const constructor_obj,
                &compile_run(isolate, context, c"x.map(()=>{}).constructor".as_ptr()),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"constructor_obj == CompileRun(isolate, context, \"x.map(()=>{}).constructor\")"
            );
            let mut decl = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str(t.p(), c"class MyTypedArray extends ".as_ptr(), constructor);
                add_move_str(&raw mut decl, t.live(), c" { }".as_ptr());
            }
            let _decl = rt::guard(&raw mut decl);
            compile_run(isolate, context, <basic_string<i8>>::c_str(&raw const decl));
            let i_isolate = isolate as *mut isolate::Isolate;
            check!(
                Protectors::is_typed_array_species_lookup_chain_intact(i_isolate),
                c"Protectors::IsTypedArraySpeciesLookupChainIntact(i_isolate)"
            );
            compile_run(isolate, context, code);
            if invalidates_species_protector {
                check!(
                    !Protectors::is_typed_array_species_lookup_chain_intact(i_isolate),
                    c"!Protectors::IsTypedArraySpeciesLookupChainIntact(i_isolate)"
                );
            } else {
                check!(
                    Protectors::is_typed_array_species_lookup_chain_intact(i_isolate),
                    c"Protectors::IsTypedArraySpeciesLookupChainIntact(i_isolate)"
                );
            }
            let my_typed_array = compile_run(isolate, context, c"MyTypedArray".as_ptr());
            let _cmp = cmp_eq_impl_value(
                &raw const my_typed_array,
                &compile_run(isolate, context, c"x.slice().constructor".as_ptr()),
            );
            rt::check!(_cmp, v8_fatal, c"my_typed_array == CompileRun(isolate, context, \"x.slice().constructor\")");
            let _cmp = cmp_eq_impl_value(
                &raw const my_typed_array,
                &compile_run(isolate, context, c"x.subarray().constructor".as_ptr()),
            );
            rt::check!(_cmp, v8_fatal, c"my_typed_array == CompileRun(isolate, context, \"x.subarray().constructor\")");
            let _cmp = cmp_eq_impl_value(
                &raw const my_typed_array,
                &compile_run(isolate, context, c"x.map(()=>{}).constructor".as_ptr()),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"my_typed_array == CompileRun(isolate, context, \"x.map(()=>{}).constructor\")"
            );
        }
        Isolate::exit(isolate);
        Isolate::dispose(isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTestCopyContentsTypedArrayTest {
    pub base: TypedArraysTest,
}

impl TypedArraysTestCopyContentsTypedArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"var a = new Uint8Array(4);a[0] = 0;a[1] = 1;a[2] = 2;a[3] = 3;".as_ptr(),
        );
        TypedArraysTest::test_array_buffer_view_contents(this as *mut TypedArraysTest, false);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypedArraysTestCopyContentsTypedArrayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypedArraysTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CopyContentsTypedArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            get_type_id_typed_arrays_test(),
            SuiteApiResolver::<TypedArraysTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<TypedArraysTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                113,
            ),
            UniquePtrTypedArraysTestCopyContentsTypedArrayTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypedArraysTestCopyContentsTypedArrayTest>>(TestFactoryImplVtable::<TypedArraysTestCopyContentsTypedArrayTest>::new_typed_arrays_test_copy_contents_typed_array_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedArraysTestCopyContentsTypedArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedArraysTest::construct(this as *mut TypedArraysTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPED_ARRAYS_TEST_COPY_CONTENTS_TYPED_ARRAY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypedArraysTest::destroy(this as *mut TypedArraysTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTestCopyContentsTypedArrayTestVtable {
    pub destroy: unsafe fn(*mut TypedArraysTestCopyContentsTypedArrayTest),
    pub delete: unsafe fn(*mut TypedArraysTestCopyContentsTypedArrayTest),
    pub set_up: unsafe fn(*mut TypedArraysTestCopyContentsTypedArrayTest),
    pub tear_down: unsafe fn(*mut TypedArraysTestCopyContentsTypedArrayTest),
    pub test_body: unsafe fn(*mut TypedArraysTestCopyContentsTypedArrayTest),
    pub setup: unsafe fn(*mut TypedArraysTestCopyContentsTypedArrayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_ARRAYS_TEST_COPY_CONTENTS_TYPED_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedArraysTestCopyContentsTypedArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysTestCopyContentsTypedArrayTestVtable {
        destroy: TypedArraysTestCopyContentsTypedArrayTest::destroy,
        delete: |p0| unsafe {
            TypedArraysTestCopyContentsTypedArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedArraysTestCopyContentsTypedArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTestCopyContentsArrayTest {
    pub base: TypedArraysTest,
}

impl TypedArraysTestCopyContentsArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"var a = new Uint8Array([0, 1, 2, 3]);".as_ptr(),
        );
        TypedArraysTest::test_array_buffer_view_contents(this as *mut TypedArraysTest, false);
    }
}

pub static TYPED_ARRAYS_TEST_COPY_CONTENTS_ARRAY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typed_arrays_test_copy_contents_array_test_test_info() {
    *TYPED_ARRAYS_TEST_COPY_CONTENTS_ARRAY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypedArraysTestCopyContentsArrayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypedArraysTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CopyContentsArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    123,
                );
                t_2.live()
            },
            get_type_id_typed_arrays_test(),
            SuiteApiResolver::<TypedArraysTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                123,
            ),
            SuiteApiResolver::<TypedArraysTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                123,
            ),
            UniquePtrTypedArraysTestCopyContentsArrayTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypedArraysTestCopyContentsArrayTest>>(TestFactoryImplVtable::<TypedArraysTestCopyContentsArrayTest>::new_typed_arrays_test_copy_contents_array_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedArraysTestCopyContentsArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedArraysTest::construct(this as *mut TypedArraysTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPED_ARRAYS_TEST_COPY_CONTENTS_ARRAY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypedArraysTest::destroy(this as *mut TypedArraysTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTestCopyContentsArrayTestVtable {
    pub destroy: unsafe fn(*mut TypedArraysTestCopyContentsArrayTest),
    pub delete: unsafe fn(*mut TypedArraysTestCopyContentsArrayTest),
    pub set_up: unsafe fn(*mut TypedArraysTestCopyContentsArrayTest),
    pub tear_down: unsafe fn(*mut TypedArraysTestCopyContentsArrayTest),
    pub test_body: unsafe fn(*mut TypedArraysTestCopyContentsArrayTest),
    pub setup: unsafe fn(*mut TypedArraysTestCopyContentsArrayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_ARRAYS_TEST_COPY_CONTENTS_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedArraysTestCopyContentsArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysTestCopyContentsArrayTestVtable {
        destroy: TypedArraysTestCopyContentsArrayTest::destroy,
        delete: |p0| unsafe {
            TypedArraysTestCopyContentsArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedArraysTestCopyContentsArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTestCopyContentsViewTest {
    pub base: TypedArraysTest,
}

impl TypedArraysTestCopyContentsViewTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var b = new ArrayBuffer(6);var c = new Uint8Array(b);c[0] = -1;c[1] = -1;c[2] = 0;c[3] = 1;c[4] = 2;c[5] = 3;var a = new DataView(b, 2);".as_ptr());
        TypedArraysTest::test_array_buffer_view_contents(this as *mut TypedArraysTest, true);
    }
}

pub static TYPED_ARRAYS_TEST_COPY_CONTENTS_VIEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typed_arrays_test_copy_contents_view_test_test_info() {
    *TYPED_ARRAYS_TEST_COPY_CONTENTS_VIEW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypedArraysTestCopyContentsViewTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypedArraysTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CopyContentsView".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    128,
                );
                t_2.live()
            },
            get_type_id_typed_arrays_test(),
            SuiteApiResolver::<TypedArraysTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver::<TypedArraysTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                128,
            ),
            UniquePtrTypedArraysTestCopyContentsViewTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypedArraysTestCopyContentsViewTest>>(TestFactoryImplVtable::<TypedArraysTestCopyContentsViewTest>::new_typed_arrays_test_copy_contents_view_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedArraysTestCopyContentsViewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypedArraysTest::construct(this as *mut TypedArraysTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPED_ARRAYS_TEST_COPY_CONTENTS_VIEW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypedArraysTest::destroy(this as *mut TypedArraysTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTestCopyContentsViewTestVtable {
    pub destroy: unsafe fn(*mut TypedArraysTestCopyContentsViewTest),
    pub delete: unsafe fn(*mut TypedArraysTestCopyContentsViewTest),
    pub set_up: unsafe fn(*mut TypedArraysTestCopyContentsViewTest),
    pub tear_down: unsafe fn(*mut TypedArraysTestCopyContentsViewTest),
    pub test_body: unsafe fn(*mut TypedArraysTestCopyContentsViewTest),
    pub setup: unsafe fn(*mut TypedArraysTestCopyContentsViewTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_ARRAYS_TEST_COPY_CONTENTS_VIEW_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedArraysTestCopyContentsViewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysTestCopyContentsViewTestVtable {
        destroy: TypedArraysTestCopyContentsViewTest::destroy,
        delete: |p0| unsafe {
            TypedArraysTestCopyContentsViewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedArraysTestCopyContentsViewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTestSpeciesConstructorTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl TypedArraysUninitializedTestSpeciesConstructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut code: [i8; 29] = const { rt::chars(b"x.constructor = MyTypedArray") };
        test_species_protector(&raw mut code as *mut i8, true);
    }
}

pub static TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typed_arrays_uninitialized_test_species_constructor_test_test_info() {
    *TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_CONSTRUCTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypedArraysUninitializedTestSpeciesConstructorTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TypedArraysUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"SpeciesConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    142,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                142,
            ),
            UniquePtrTypedArraysUninitializedTestSpeciesConstructorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypedArraysUninitializedTestSpeciesConstructorTest>>(TestFactoryImplVtable::<TypedArraysUninitializedTestSpeciesConstructorTest>::new_typed_arrays_uninitialized_test_species_constructor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedArraysUninitializedTestSpeciesConstructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_CONSTRUCTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTestSpeciesConstructorTestVtable {
    pub destroy: unsafe fn(*mut TypedArraysUninitializedTestSpeciesConstructorTest),
    pub delete: unsafe fn(*mut TypedArraysUninitializedTestSpeciesConstructorTest),
    pub set_up: unsafe fn(*mut TypedArraysUninitializedTestSpeciesConstructorTest),
    pub tear_down: unsafe fn(*mut TypedArraysUninitializedTestSpeciesConstructorTest),
    pub test_body: unsafe fn(*mut TypedArraysUninitializedTestSpeciesConstructorTest),
    pub setup: unsafe fn(*mut TypedArraysUninitializedTestSpeciesConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_CONSTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedArraysUninitializedTestSpeciesConstructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysUninitializedTestSpeciesConstructorTestVtable {
        destroy: TypedArraysUninitializedTestSpeciesConstructorTest::destroy,
        delete: |p0| unsafe {
            TypedArraysUninitializedTestSpeciesConstructorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedArraysUninitializedTestSpeciesConstructorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTestSpeciesConstructorAccessorTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl TypedArraysUninitializedTestSpeciesConstructorAccessorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut code: [i8; 71] =
            const { rt::chars(b"Object.defineProperty(x, 'constructor',{get() {return MyTypedArray;}})") };
        test_species_protector(&raw mut code as *mut i8, true);
    }
}

pub static TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_CONSTRUCTOR_ACCESSOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typed_arrays_uninitialized_test_species_constructor_accessor_test_test_info() {
    *TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_CONSTRUCTOR_ACCESSOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypedArraysUninitializedTestSpeciesConstructorAccessorTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TypedArraysUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"SpeciesConstructorAccessor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                147,
            ),
            UniquePtrTypedArraysUninitializedTestSpeciesConstructorAccessorTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<TypedArraysUninitializedTestSpeciesConstructorAccessorTest>,
                >(TestFactoryImplVtable::<
                    TypedArraysUninitializedTestSpeciesConstructorAccessorTest,
                >::new_typed_arrays_uninitialized_test_species_constructor_accessor_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedArraysUninitializedTestSpeciesConstructorAccessorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_CONSTRUCTOR_ACCESSOR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTestSpeciesConstructorAccessorTestVtable {
    pub destroy: unsafe fn(*mut TypedArraysUninitializedTestSpeciesConstructorAccessorTest),
    pub delete: unsafe fn(*mut TypedArraysUninitializedTestSpeciesConstructorAccessorTest),
    pub set_up: unsafe fn(*mut TypedArraysUninitializedTestSpeciesConstructorAccessorTest),
    pub tear_down: unsafe fn(*mut TypedArraysUninitializedTestSpeciesConstructorAccessorTest),
    pub test_body: unsafe fn(*mut TypedArraysUninitializedTestSpeciesConstructorAccessorTest),
    pub setup: unsafe fn(
        *mut TypedArraysUninitializedTestSpeciesConstructorAccessorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_CONSTRUCTOR_ACCESSOR_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedArraysUninitializedTestSpeciesConstructorAccessorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysUninitializedTestSpeciesConstructorAccessorTestVtable {
        destroy: TypedArraysUninitializedTestSpeciesConstructorAccessorTest::destroy,
        delete: |p0| unsafe {
            TypedArraysUninitializedTestSpeciesConstructorAccessorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedArraysUninitializedTestSpeciesConstructorAccessorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTestSpeciesModifiedTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl TypedArraysUninitializedTestSpeciesModifiedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut code: [i8; 73] =
            const { rt::chars(b"Object.defineProperty(constructor, Symbol.species, {value:MyTypedArray})") };
        test_species_protector(&raw mut code as *mut i8, true);
    }
}

pub static TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_MODIFIED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typed_arrays_uninitialized_test_species_modified_test_test_info() {
    *TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_MODIFIED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypedArraysUninitializedTestSpeciesModifiedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TypedArraysUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"SpeciesModified".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    153,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                153,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                153,
            ),
            UniquePtrTypedArraysUninitializedTestSpeciesModifiedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypedArraysUninitializedTestSpeciesModifiedTest>>(TestFactoryImplVtable::<TypedArraysUninitializedTestSpeciesModifiedTest>::new_typed_arrays_uninitialized_test_species_modified_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedArraysUninitializedTestSpeciesModifiedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_MODIFIED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTestSpeciesModifiedTestVtable {
    pub destroy: unsafe fn(*mut TypedArraysUninitializedTestSpeciesModifiedTest),
    pub delete: unsafe fn(*mut TypedArraysUninitializedTestSpeciesModifiedTest),
    pub set_up: unsafe fn(*mut TypedArraysUninitializedTestSpeciesModifiedTest),
    pub tear_down: unsafe fn(*mut TypedArraysUninitializedTestSpeciesModifiedTest),
    pub test_body: unsafe fn(*mut TypedArraysUninitializedTestSpeciesModifiedTest),
    pub setup: unsafe fn(*mut TypedArraysUninitializedTestSpeciesModifiedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_MODIFIED_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedArraysUninitializedTestSpeciesModifiedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysUninitializedTestSpeciesModifiedTestVtable {
        destroy: TypedArraysUninitializedTestSpeciesModifiedTest::destroy,
        delete: |p0| unsafe {
            TypedArraysUninitializedTestSpeciesModifiedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedArraysUninitializedTestSpeciesModifiedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTestSpeciesParentConstructorTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl TypedArraysUninitializedTestSpeciesParentConstructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut code: [i8; 49] = const { rt::chars(b"constructor.prototype.constructor = MyTypedArray") };
        test_species_protector(&raw mut code as *mut i8, true);
    }
}

pub static TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_PARENT_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_typed_arrays_uninitialized_test_species_parent_constructor_test_test_info() {
    *TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_PARENT_CONSTRUCTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypedArraysUninitializedTestSpeciesParentConstructorTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TypedArraysUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"SpeciesParentConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    160,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                160,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                160,
            ),
            UniquePtrTypedArraysUninitializedTestSpeciesParentConstructorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypedArraysUninitializedTestSpeciesParentConstructorTest>>(TestFactoryImplVtable::<TypedArraysUninitializedTestSpeciesParentConstructorTest>::new_typed_arrays_uninitialized_test_species_parent_constructor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedArraysUninitializedTestSpeciesParentConstructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_PARENT_CONSTRUCTOR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTestSpeciesParentConstructorTestVtable {
    pub destroy: unsafe fn(*mut TypedArraysUninitializedTestSpeciesParentConstructorTest),
    pub delete: unsafe fn(*mut TypedArraysUninitializedTestSpeciesParentConstructorTest),
    pub set_up: unsafe fn(*mut TypedArraysUninitializedTestSpeciesParentConstructorTest),
    pub tear_down: unsafe fn(*mut TypedArraysUninitializedTestSpeciesParentConstructorTest),
    pub test_body: unsafe fn(*mut TypedArraysUninitializedTestSpeciesParentConstructorTest),
    pub setup:
        unsafe fn(*mut TypedArraysUninitializedTestSpeciesParentConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_PARENT_CONSTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedArraysUninitializedTestSpeciesParentConstructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysUninitializedTestSpeciesParentConstructorTestVtable {
        destroy: TypedArraysUninitializedTestSpeciesParentConstructorTest::destroy,
        delete: |p0| unsafe {
            TypedArraysUninitializedTestSpeciesParentConstructorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedArraysUninitializedTestSpeciesParentConstructorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTestSpeciesProtoTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl TypedArraysUninitializedTestSpeciesProtoTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut code: [i8; 37] = const { rt::chars(b"x.__proto__ = MyTypedArray.prototype") };
        test_species_protector(&raw mut code as *mut i8, false);
    }
}

pub static TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_PROTO_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_typed_arrays_uninitialized_test_species_proto_test_test_info() {
    *TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_PROTO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypedArraysUninitializedTestSpeciesProtoTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TypedArraysUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"SpeciesProto".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    165,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                165,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                165,
            ),
            UniquePtrTypedArraysUninitializedTestSpeciesProtoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypedArraysUninitializedTestSpeciesProtoTest>>(TestFactoryImplVtable::<TypedArraysUninitializedTestSpeciesProtoTest>::new_typed_arrays_uninitialized_test_species_proto_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedArraysUninitializedTestSpeciesProtoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_PROTO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTestSpeciesProtoTestVtable {
    pub destroy: unsafe fn(*mut TypedArraysUninitializedTestSpeciesProtoTest),
    pub delete: unsafe fn(*mut TypedArraysUninitializedTestSpeciesProtoTest),
    pub set_up: unsafe fn(*mut TypedArraysUninitializedTestSpeciesProtoTest),
    pub tear_down: unsafe fn(*mut TypedArraysUninitializedTestSpeciesProtoTest),
    pub test_body: unsafe fn(*mut TypedArraysUninitializedTestSpeciesProtoTest),
    pub setup: unsafe fn(*mut TypedArraysUninitializedTestSpeciesProtoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_PROTO_TEST_VTABLE: rt::Const<(
    rt::VTable<TypedArraysUninitializedTestSpeciesProtoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysUninitializedTestSpeciesProtoTestVtable {
        destroy: TypedArraysUninitializedTestSpeciesProtoTest::destroy,
        delete: |p0| unsafe {
            TypedArraysUninitializedTestSpeciesProtoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TypedArraysUninitializedTestSpeciesProtoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
