// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/typedarrays-unittest.cc

use std::ptr;
use crate::include::v8_array_buffer::{ArrayBufferAllocator, ArrayBufferView};
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{CreateParams, Isolate};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrTypedArraysTestCopyContentsArrayTest, UniquePtrTypedArraysTestCopyContentsTypedArrayTest,
    UniquePtrTypedArraysTestCopyContentsViewTest, UniquePtrTypedArraysUninitializedTestSpeciesConstructorAccessorTest,
    UniquePtrTypedArraysUninitializedTestSpeciesConstructorTest,
    UniquePtrTypedArraysUninitializedTestSpeciesModifiedTest,
    UniquePtrTypedArraysUninitializedTestSpeciesParentConstructorTest,
    UniquePtrTypedArraysUninitializedTestSpeciesProtoTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::{add_str_copy, add_string, string};
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::execution::isolate;
use crate::src::execution::protectors::Protectors;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_value;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_platform_with_default_platform_mixin, get_type_id_typed_arrays_test,
};
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTest {
    pub base: TestWithContext,
}

rt::derives!(TypedArraysTest, base: TestWithContext);

impl TypedArraysTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPED_ARRAYS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }

    #[inline]
    pub unsafe fn test_array_buffer_view_contents(&self, should_use_buffer: bool) {
        let obj_a = Local::<Object>::cast(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"a".p()))),
            )
            .to_local_checked(),
        );
        check!(obj_a.is_array_buffer_view(), c"obj_a->IsArrayBufferView()");
        let array_buffer_view = Local::<ArrayBufferView>::cast_object(obj_a);
        check_eq!(
            array_buffer_view.has_buffer(),
            should_use_buffer,
            c"array_buffer_view->HasBuffer() == should_use_buffer"
        );
        let mut contents: [u8; 4] = [23, 23, 23, 23];
        check_eq!(
            rt::len(contents.p()),
            array_buffer_view.copy_contents(contents.p().cast(), rt::len(contents.p())),
            c"sizeof(contents) == array_buffer_view->CopyContents(contents, sizeof(contents))"
        );
        check_eq!(
            array_buffer_view.has_buffer(),
            should_use_buffer,
            c"array_buffer_view->HasBuffer() == should_use_buffer"
        );
        for i in 0..rt::len(contents.p()) {
            let _cmp = i == *contents.p().cast::<u8>().add(i) as usize;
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
    type_info: ptr::null(),
    slots: TypedArraysTestVtable {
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

pub unsafe fn compile_run(isolate: Ptr<Isolate>, context: Local<Context>, source: Ptr<i8>) -> Local<Value> {
    let source_str = Ptr::to(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1)).to_local_checked();
    let script = Ptr::to(&mut Script::compile(context, source_str, Ptr::null())).to_local_checked();
    Ptr::to(&mut script.run(context)).to_local_checked()
}

pub unsafe fn test_species_protector(code: Ptr<i8>, invalidates_species_protector: bool) {
    rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = allocator.get();
    rt::local!(typed_array_constructors, [string; 12]);
    *typed_array_constructors.cast::<string>().m() = string::with_value(c"Uint8Array".p(), rt::zeroed!(allocator<i8>));
    *typed_array_constructors.cast::<string>().add(1).m() =
        string::with_value(c"Int8Array".p(), rt::zeroed!(allocator<i8>));
    *typed_array_constructors.cast::<string>().add(2).m() =
        string::with_value(c"Uint16Array".p(), rt::zeroed!(allocator<i8>));
    *typed_array_constructors.cast::<string>().add(3).m() =
        string::with_value(c"Int16Array".p(), rt::zeroed!(allocator<i8>));
    *typed_array_constructors.cast::<string>().add(4).m() =
        string::with_value(c"Uint32Array".p(), rt::zeroed!(allocator<i8>));
    *typed_array_constructors.cast::<string>().add(5).m() =
        string::with_value(c"Int32Array".p(), rt::zeroed!(allocator<i8>));
    *typed_array_constructors.cast::<string>().add(6).m() =
        string::with_value(c"BigUint64Array".p(), rt::zeroed!(allocator<i8>));
    *typed_array_constructors.cast::<string>().add(7).m() =
        string::with_value(c"BigInt64Array".p(), rt::zeroed!(allocator<i8>));
    *typed_array_constructors.cast::<string>().add(8).m() =
        string::with_value(c"Uint8ClampedArray".p(), rt::zeroed!(allocator<i8>));
    *typed_array_constructors.cast::<string>().add(9).m() =
        string::with_value(c"Float32Array".p(), rt::zeroed!(allocator<i8>));
    *typed_array_constructors.cast::<string>().add(10).m() =
        string::with_value(c"Float64Array".p(), rt::zeroed!(allocator<i8>));
    *typed_array_constructors.cast::<string>().add(11).m() =
        string::with_value(c"Float16Array".p(), rt::zeroed!(allocator<i8>));
    let _typed_array_constructors = rt::guard(typed_array_constructors);
    for constructor in rt::each_in(typed_array_constructors) {
        let isolate = Isolate::make(create_params);
        isolate.enter();
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let context = Context::make(
                isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            rt::object!(try_catch = TryCatch::construct(isolate));
            {
                rt::object!(string, t = add_str_copy(c"let x = new ".p(), constructor));
                rt::object!(string, t_2 = add_string(t, c"();".p()));
                compile_run(isolate, context, t_2.c_str());
            }
            {
                rt::object!(string, t = add_str_copy(c"let constructor = ".p(), constructor));
                rt::object!(string, t_2 = add_string(t, c";".p()));
                compile_run(isolate, context, t_2.c_str());
            }
            let constructor_obj = compile_run(isolate, context, constructor.c_str());
            let _cmp = cmp_eq_impl_value(
                constructor_obj.p(),
                Ptr::to(&mut compile_run(isolate, context, c"x.slice().constructor".p())),
            );
            rt::check!(_cmp, v8_fatal, c"constructor_obj == CompileRun(isolate, context, \"x.slice().constructor\")");
            let _cmp = cmp_eq_impl_value(
                constructor_obj.p(),
                Ptr::to(&mut compile_run(isolate, context, c"x.subarray().constructor".p())),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"constructor_obj == CompileRun(isolate, context, \"x.subarray().constructor\")"
            );
            let _cmp = cmp_eq_impl_value(
                constructor_obj.p(),
                Ptr::to(&mut compile_run(isolate, context, c"x.map(()=>{}).constructor".p())),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"constructor_obj == CompileRun(isolate, context, \"x.map(()=>{}).constructor\")"
            );
            let mut decl = rt::room!(string);
            {
                rt::object!(string, t = add_str_copy(c"class MyTypedArray extends ".p(), constructor));
                add_string(decl.p(), t, c" { }".p());
            }
            let _decl = rt::guard(decl.p());
            compile_run(isolate, context, decl.c_str());
            let i_isolate = isolate.cast::<isolate::Isolate>();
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
            let my_typed_array = compile_run(isolate, context, c"MyTypedArray".p());
            let _cmp = cmp_eq_impl_value(
                my_typed_array.p(),
                Ptr::to(&mut compile_run(isolate, context, c"x.slice().constructor".p())),
            );
            rt::check!(_cmp, v8_fatal, c"my_typed_array == CompileRun(isolate, context, \"x.slice().constructor\")");
            let _cmp = cmp_eq_impl_value(
                my_typed_array.p(),
                Ptr::to(&mut compile_run(isolate, context, c"x.subarray().constructor".p())),
            );
            rt::check!(_cmp, v8_fatal, c"my_typed_array == CompileRun(isolate, context, \"x.subarray().constructor\")");
            let _cmp = cmp_eq_impl_value(
                my_typed_array.p(),
                Ptr::to(&mut compile_run(isolate, context, c"x.map(()=>{}).constructor".p())),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"my_typed_array == CompileRun(isolate, context, \"x.map(()=>{}).constructor\")"
            );
        }
        isolate.exit();
        isolate.dispose();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTestCopyContentsTypedArrayTest {
    pub base: TypedArraysTest,
}

rt::derives!(TypedArraysTestCopyContentsTypedArrayTest, base: TypedArraysTest);

impl TypedArraysTestCopyContentsTypedArrayTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"var a = new Uint8Array(4);a[0] = 0;a[1] = 1;a[2] = 2;a[3] = 3;".p());
        self.test_array_buffer_view_contents(false);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedArraysTest".p(), rt::zeroed!(allocator<i8>))).0), c"CopyContentsTypedArray".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 113)).0), get_type_id_typed_arrays_test(), SuiteApiResolver::<TypedArraysTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), 113), SuiteApiResolver::<TypedArraysTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), 113), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedArraysTestCopyContentsTypedArrayTest>(TestFactoryImpl::<TypedArraysTestCopyContentsTypedArrayTest>::new_typed_arrays_test_copy_contents_typed_array_test())).0).release().cast())
    };
}

impl TypedArraysTestCopyContentsTypedArrayTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedArraysTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPED_ARRAYS_TEST_COPY_CONTENTS_TYPED_ARRAY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedArraysTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TypedArraysTestCopyContentsTypedArrayTestVtable {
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
pub struct TypedArraysTestCopyContentsArrayTest {
    pub base: TypedArraysTest,
}

rt::derives!(TypedArraysTestCopyContentsArrayTest, base: TypedArraysTest);

impl TypedArraysTestCopyContentsArrayTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"var a = new Uint8Array([0, 1, 2, 3]);".p());
        self.test_array_buffer_view_contents(false);
    }
}

pub static TYPED_ARRAYS_TEST_COPY_CONTENTS_ARRAY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typed_arrays_test_copy_contents_array_test_test_info() {
    *TYPED_ARRAYS_TEST_COPY_CONTENTS_ARRAY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedArraysTest".p(), rt::zeroed!(allocator<i8>))).0), c"CopyContentsArray".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 123)).0), get_type_id_typed_arrays_test(), SuiteApiResolver::<TypedArraysTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), 123), SuiteApiResolver::<TypedArraysTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), 123), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedArraysTestCopyContentsArrayTest>(TestFactoryImpl::<TypedArraysTestCopyContentsArrayTest>::new_typed_arrays_test_copy_contents_array_test())).0).release().cast())
    };
}

impl TypedArraysTestCopyContentsArrayTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedArraysTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TYPED_ARRAYS_TEST_COPY_CONTENTS_ARRAY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedArraysTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TypedArraysTestCopyContentsArrayTestVtable {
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
pub struct TypedArraysTestCopyContentsViewTest {
    pub base: TypedArraysTest,
}

rt::derives!(TypedArraysTestCopyContentsViewTest, base: TypedArraysTest);

impl TypedArraysTestCopyContentsViewTest {
    pub unsafe fn test_body(&self) {
        TestWithIsolate::run_js(self, c"var b = new ArrayBuffer(6);var c = new Uint8Array(b);c[0] = -1;c[1] = -1;c[2] = 0;c[3] = 1;c[4] = 2;c[5] = 3;var a = new DataView(b, 2);".p());
        self.test_array_buffer_view_contents(true);
    }
}

pub static TYPED_ARRAYS_TEST_COPY_CONTENTS_VIEW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typed_arrays_test_copy_contents_view_test_test_info() {
    *TYPED_ARRAYS_TEST_COPY_CONTENTS_VIEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedArraysTest".p(), rt::zeroed!(allocator<i8>))).0), c"CopyContentsView".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 128)).0), get_type_id_typed_arrays_test(), SuiteApiResolver::<TypedArraysTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), 128), SuiteApiResolver::<TypedArraysTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), 128), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedArraysTestCopyContentsViewTest>(TestFactoryImpl::<TypedArraysTestCopyContentsViewTest>::new_typed_arrays_test_copy_contents_view_test())).0).release().cast())
    };
}

impl TypedArraysTestCopyContentsViewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedArraysTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPED_ARRAYS_TEST_COPY_CONTENTS_VIEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedArraysTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TypedArraysTestCopyContentsViewTestVtable {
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
pub struct TypedArraysUninitializedTestSpeciesConstructorTest {
    pub base: TestWithPlatform,
}

rt::derives!(TypedArraysUninitializedTestSpeciesConstructorTest, base: TestWithPlatform);

impl TypedArraysUninitializedTestSpeciesConstructorTest {
    pub unsafe fn test_body(&self) {
        let mut code: [i8; 29] = const { rt::chars(b"x.constructor = MyTypedArray") };
        test_species_protector(code.p().cast(), true);
    }
}

pub static TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typed_arrays_uninitialized_test_species_constructor_test_test_info() {
    *TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_CONSTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedArraysUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeciesConstructor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 142)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), 142), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), 142), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedArraysUninitializedTestSpeciesConstructorTest>(TestFactoryImpl::<TypedArraysUninitializedTestSpeciesConstructorTest>::new_typed_arrays_uninitialized_test_species_constructor_test())).0).release().cast())
    };
}

impl TypedArraysUninitializedTestSpeciesConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_CONSTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: TypedArraysUninitializedTestSpeciesConstructorTestVtable {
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
pub struct TypedArraysUninitializedTestSpeciesConstructorAccessorTest {
    pub base: TestWithPlatform,
}

rt::derives!(TypedArraysUninitializedTestSpeciesConstructorAccessorTest, base: TestWithPlatform);

impl TypedArraysUninitializedTestSpeciesConstructorAccessorTest {
    pub unsafe fn test_body(&self) {
        let mut code: [i8; 71] =
            const { rt::chars(b"Object.defineProperty(x, 'constructor',{get() {return MyTypedArray;}})") };
        test_species_protector(code.p().cast(), true);
    }
}

pub static TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_CONSTRUCTOR_ACCESSOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typed_arrays_uninitialized_test_species_constructor_accessor_test_test_info() {
    *TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_CONSTRUCTOR_ACCESSOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedArraysUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeciesConstructorAccessor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 147)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), 147), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), 147), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedArraysUninitializedTestSpeciesConstructorAccessorTest>(TestFactoryImpl::<TypedArraysUninitializedTestSpeciesConstructorAccessorTest>::new_typed_arrays_uninitialized_test_species_constructor_accessor_test())).0).release().cast())
    };
}

impl TypedArraysUninitializedTestSpeciesConstructorAccessorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_CONSTRUCTOR_ACCESSOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: TypedArraysUninitializedTestSpeciesConstructorAccessorTestVtable {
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
pub struct TypedArraysUninitializedTestSpeciesModifiedTest {
    pub base: TestWithPlatform,
}

rt::derives!(TypedArraysUninitializedTestSpeciesModifiedTest, base: TestWithPlatform);

impl TypedArraysUninitializedTestSpeciesModifiedTest {
    pub unsafe fn test_body(&self) {
        let mut code: [i8; 73] =
            const { rt::chars(b"Object.defineProperty(constructor, Symbol.species, {value:MyTypedArray})") };
        test_species_protector(code.p().cast(), true);
    }
}

pub static TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_MODIFIED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typed_arrays_uninitialized_test_species_modified_test_test_info() {
    *TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_MODIFIED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedArraysUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeciesModified".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 153)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), 153), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), 153), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedArraysUninitializedTestSpeciesModifiedTest>(TestFactoryImpl::<TypedArraysUninitializedTestSpeciesModifiedTest>::new_typed_arrays_uninitialized_test_species_modified_test())).0).release().cast())
    };
}

impl TypedArraysUninitializedTestSpeciesModifiedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_MODIFIED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: TypedArraysUninitializedTestSpeciesModifiedTestVtable {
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
pub struct TypedArraysUninitializedTestSpeciesParentConstructorTest {
    pub base: TestWithPlatform,
}

rt::derives!(TypedArraysUninitializedTestSpeciesParentConstructorTest, base: TestWithPlatform);

impl TypedArraysUninitializedTestSpeciesParentConstructorTest {
    pub unsafe fn test_body(&self) {
        let mut code: [i8; 49] = const { rt::chars(b"constructor.prototype.constructor = MyTypedArray") };
        test_species_protector(code.p().cast(), true);
    }
}

pub static TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_PARENT_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_typed_arrays_uninitialized_test_species_parent_constructor_test_test_info() {
    *TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_PARENT_CONSTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedArraysUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeciesParentConstructor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 160)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), 160), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), 160), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedArraysUninitializedTestSpeciesParentConstructorTest>(TestFactoryImpl::<TypedArraysUninitializedTestSpeciesParentConstructorTest>::new_typed_arrays_uninitialized_test_species_parent_constructor_test())).0).release().cast())
    };
}

impl TypedArraysUninitializedTestSpeciesParentConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_PARENT_CONSTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: TypedArraysUninitializedTestSpeciesParentConstructorTestVtable {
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
pub struct TypedArraysUninitializedTestSpeciesProtoTest {
    pub base: TestWithPlatform,
}

rt::derives!(TypedArraysUninitializedTestSpeciesProtoTest, base: TestWithPlatform);

impl TypedArraysUninitializedTestSpeciesProtoTest {
    pub unsafe fn test_body(&self) {
        let mut code: [i8; 37] = const { rt::chars(b"x.__proto__ = MyTypedArray.prototype") };
        test_species_protector(code.p().cast(), false);
    }
}

pub static TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_PROTO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_typed_arrays_uninitialized_test_species_proto_test_test_info() {
    *TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_PROTO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TypedArraysUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpeciesProto".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 165)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), 165), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/objects/typedarrays-unittest.cc".p(), 165), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTypedArraysUninitializedTestSpeciesProtoTest>(TestFactoryImpl::<TypedArraysUninitializedTestSpeciesProtoTest>::new_typed_arrays_uninitialized_test_species_proto_test())).0).release().cast())
    };
}

impl TypedArraysUninitializedTestSpeciesProtoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TYPED_ARRAYS_UNINITIALIZED_TEST_SPECIES_PROTO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: TypedArraysUninitializedTestSpeciesProtoTestVtable {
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
