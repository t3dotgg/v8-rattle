// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/typedarrays-unittest.cc

use crate::include::v8_array_buffer::{ArrayBufferView, ArrayBuffer_Allocator};
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_5a10_a5a10, make_unique_T_712, unique_ptr_200f, unique_ptr_5cb7, unique_ptr_6c13, unique_ptr_9e0f,
    unique_ptr_Allocator, unique_ptr_cd9c, unique_ptr_dbf9, unique_ptr_e497,
};
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, string,
};
use crate::src::base::logging::{CmpEQImpl_bool_bool, CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::execution::protectors::Protectors;
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_Local_Value_ref_Local_Value_ref, CmpEQImpl_usize_u8};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithPlatform, GetTypeId_TypedArraysTest,
};
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTest {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTest_vtable {
    pub destroy: unsafe fn(*mut TypedArraysTest),
    pub delete: unsafe fn(*mut TypedArraysTest),
    pub SetUp: unsafe fn(*mut TypedArraysTest),
    pub TearDown: unsafe fn(*mut TypedArraysTest),
    pub TestBody: unsafe fn(*mut TypedArraysTest),
    pub Setup: unsafe fn(*mut TypedArraysTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedArraysTest_VTABLE: rt::Const<(rt::VTable<TypedArraysTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysTest_vtable {
        destroy: TypedArraysTest::dtor,
        delete: |p0| unsafe {
            TypedArraysTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedArraysTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const TypedArraysTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn TestArrayBufferViewContents(this: *mut Self, should_use_buffer: bool) {
        let obj_a = Local::<Object>::v8_Cast_T_416_d5435::<Value>(MaybeLocal::<Value>::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                >::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
                )))),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"a".as_ptr(),
                    ),
                ),
            ),
        ));
        rt::check!(
            Value::IsArrayBufferView(Local::<Object>::op_arrow(&raw const obj_a) as *const Value),
            V8_Fatal,
            c"obj_a->IsArrayBufferView()"
        );
        let array_buffer_view = Local::<ArrayBufferView>::v8_Cast_T_416_d5435::<Object>(obj_a);
        let _cmp = CmpEQImpl_bool_bool(
            ArrayBufferView::HasBuffer(Local::<ArrayBufferView>::op_arrow(&raw const array_buffer_view)),
            should_use_buffer,
        );
        rt::check!(_cmp, V8_Fatal, c"array_buffer_view->HasBuffer() == should_use_buffer");
        let mut contents: [u8; 4] = [23, 23, 23, 23];
        let _cmp = CmpEQImpl_usize_usize(
            size_of::<[u8; 4]>(),
            ArrayBufferView::CopyContents(
                Local::<ArrayBufferView>::op_arrow(&raw const array_buffer_view),
                &raw mut contents as *mut rt::c_void,
                size_of::<[u8; 4]>(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"sizeof(contents) == array_buffer_view->CopyContents(contents, sizeof(contents))");
        let _cmp = CmpEQImpl_bool_bool(
            ArrayBufferView::HasBuffer(Local::<ArrayBufferView>::op_arrow(&raw const array_buffer_view)),
            should_use_buffer,
        );
        rt::check!(_cmp, V8_Fatal, c"array_buffer_view->HasBuffer() == should_use_buffer");
        for i in 0..size_of::<[u8; 4]>() {
            let _cmp = CmpEQImpl_usize_u8(i, *(&raw mut contents as *mut u8).add(i));
            rt::check!(_cmp, V8_Fatal, c"i == contents[i]");
        }
    }
}

pub unsafe fn CompileRun(isolate: *mut Isolate, context: Local<Context>, source: *const i8) -> Local<Value> {
    let source_str =
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(isolate, source, new_string_type::kNormal, -1));
    let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
        context,
        source_str,
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const script), context))
}

pub unsafe fn TestSpeciesProtector(code: *mut i8, invalidates_species_protector: bool) {
    let mut allocator = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
    let _allocator = rt::guard(&raw mut allocator);
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = allocator.get();
    rt::local!(typed_array_constructors, [string; 12]);
    string::ctor_0(typed_array_constructors as *mut string, c"Uint8Array".as_ptr(), rt::zeroed!(allocator<i8>));
    string::ctor_0((typed_array_constructors as *mut string).add(1), c"Int8Array".as_ptr(), rt::zeroed!(allocator<i8>));
    string::ctor_0(
        (typed_array_constructors as *mut string).add(2),
        c"Uint16Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    string::ctor_0(
        (typed_array_constructors as *mut string).add(3),
        c"Int16Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    string::ctor_0(
        (typed_array_constructors as *mut string).add(4),
        c"Uint32Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    string::ctor_0(
        (typed_array_constructors as *mut string).add(5),
        c"Int32Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    string::ctor_0(
        (typed_array_constructors as *mut string).add(6),
        c"BigUint64Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    string::ctor_0(
        (typed_array_constructors as *mut string).add(7),
        c"BigInt64Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    string::ctor_0(
        (typed_array_constructors as *mut string).add(8),
        c"Uint8ClampedArray".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    string::ctor_0(
        (typed_array_constructors as *mut string).add(9),
        c"Float32Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    string::ctor_0(
        (typed_array_constructors as *mut string).add(10),
        c"Float64Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    string::ctor_0(
        (typed_array_constructors as *mut string).add(11),
        c"Float16Array".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    let _typed_array_constructors = rt::guard(typed_array_constructors);
    for constructor in rt::each_in(typed_array_constructors) {
        let isolate = Isolate::New(create_params);
        Isolate::Enter(isolate);
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let context = Context::New(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope = rt::guard(context_scope);
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(try_catch, isolate);
            let _try_catch = rt::guard(try_catch);
            {
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"let x = new ".as_ptr(), constructor);
                        t_2.live()
                    },
                    c"();".as_ptr(),
                );
                CompileRun(isolate, context, string::__Cr_c_str_const_e0295(t_1.live()));
            }
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_3.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_4.p(), c"let constructor = ".as_ptr(), constructor);
                        t_4.live()
                    },
                    c";".as_ptr(),
                );
                CompileRun(isolate, context, string::__Cr_c_str_const_e0295(t_3.live()));
            }
            let constructor_obj = CompileRun(isolate, context, string::__Cr_c_str_const_e0295(constructor));
            let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
                &raw const constructor_obj,
                &CompileRun(isolate, context, c"x.slice().constructor".as_ptr()),
            );
            rt::check!(_cmp, V8_Fatal, c"constructor_obj == CompileRun(isolate, context, \"x.slice().constructor\")");
            let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
                &raw const constructor_obj,
                &CompileRun(isolate, context, c"x.subarray().constructor".as_ptr()),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"constructor_obj == CompileRun(isolate, context, \"x.subarray().constructor\")"
            );
            let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
                &raw const constructor_obj,
                &CompileRun(isolate, context, c"x.map(()=>{}).constructor".as_ptr()),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"constructor_obj == CompileRun(isolate, context, \"x.map(()=>{}).constructor\")"
            );
            let mut decl = rt::room!(string);
            {
                rt::temp!(t_5, string);
                op_add_i8_char_traits_i8_allocator_i8(t_5.p(), c"class MyTypedArray extends ".as_ptr(), constructor);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    &raw mut decl,
                    t_5.live(),
                    c" { }".as_ptr(),
                );
            }
            let _decl = rt::guard(&raw mut decl);
            CompileRun(isolate, context, string::__Cr_c_str_const_e0295(&raw const decl));
            let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
            rt::check!(
                Protectors::IsTypedArraySpeciesLookupChainIntact(i_isolate),
                V8_Fatal,
                c"Protectors::IsTypedArraySpeciesLookupChainIntact(i_isolate)"
            );
            CompileRun(isolate, context, code);
            if invalidates_species_protector {
                rt::check!(
                    !Protectors::IsTypedArraySpeciesLookupChainIntact(i_isolate),
                    V8_Fatal,
                    c"!Protectors::IsTypedArraySpeciesLookupChainIntact(i_isolate)"
                );
            } else {
                rt::check!(
                    Protectors::IsTypedArraySpeciesLookupChainIntact(i_isolate),
                    V8_Fatal,
                    c"Protectors::IsTypedArraySpeciesLookupChainIntact(i_isolate)"
                );
            }
            let my_typed_array = CompileRun(isolate, context, c"MyTypedArray".as_ptr());
            let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
                &raw const my_typed_array,
                &CompileRun(isolate, context, c"x.slice().constructor".as_ptr()),
            );
            rt::check!(_cmp, V8_Fatal, c"my_typed_array == CompileRun(isolate, context, \"x.slice().constructor\")");
            let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
                &raw const my_typed_array,
                &CompileRun(isolate, context, c"x.subarray().constructor".as_ptr()),
            );
            rt::check!(_cmp, V8_Fatal, c"my_typed_array == CompileRun(isolate, context, \"x.subarray().constructor\")");
            let _cmp = CmpEQImpl_Local_Value_ref_Local_Value_ref(
                &raw const my_typed_array,
                &CompileRun(isolate, context, c"x.map(()=>{}).constructor".as_ptr()),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"my_typed_array == CompileRun(isolate, context, \"x.map(()=>{}).constructor\")"
            );
        }
        Isolate::Exit(isolate);
        Isolate::Dispose(isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTest_CopyContentsTypedArray_Test {
    pub base: TypedArraysTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTest_CopyContentsTypedArray_Test_vtable {
    pub destroy: unsafe fn(*mut TypedArraysTest_CopyContentsTypedArray_Test),
    pub delete: unsafe fn(*mut TypedArraysTest_CopyContentsTypedArray_Test),
    pub SetUp: unsafe fn(*mut TypedArraysTest_CopyContentsTypedArray_Test),
    pub TearDown: unsafe fn(*mut TypedArraysTest_CopyContentsTypedArray_Test),
    pub TestBody: unsafe fn(*mut TypedArraysTest_CopyContentsTypedArray_Test),
    pub Setup: unsafe fn(*mut TypedArraysTest_CopyContentsTypedArray_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedArraysTest_CopyContentsTypedArray_Test_VTABLE: rt::Const<(
    rt::VTable<TypedArraysTest_CopyContentsTypedArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysTest_CopyContentsTypedArray_Test_vtable {
        destroy: TypedArraysTest_CopyContentsTypedArray_Test::dtor,
        delete: |p0| unsafe {
            TypedArraysTest_CopyContentsTypedArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedArraysTest_CopyContentsTypedArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedArraysTest_CopyContentsTypedArray_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"var a = new Uint8Array(4);a[0] = 0;a[1] = 1;a[2] = 2;a[3] = 3;".as_ptr(),
        );
        TypedArraysTest::TestArrayBufferViewContents(this as *mut TypedArraysTest, false);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedArraysTest::ctor(this as *mut TypedArraysTest);
        *(this as *mut *const rt::Table) =
            &raw const TypedArraysTest_CopyContentsTypedArray_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypedArraysTest_CopyContentsTypedArray_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypedArraysTest_CopyContentsTypedArray_Test_test_info_() {
    *TypedArraysTest_CopyContentsTypedArray_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5cb7);
        string::ctor_0(t_1.p(), c"TypedArraysTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CopyContentsTypedArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TypedArraysTest(),
            SuiteApiResolver::<TypedArraysTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<TypedArraysTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                113,
            ),
            unique_ptr_5cb7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TypedArraysTest_CopyContentsTypedArray_Test>>(
                    TestFactoryImpl::<TypedArraysTest_CopyContentsTypedArray_Test>::internal_new_05a8d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedArraysTest_CopyContentsTypedArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedArraysTest::dtor(this as *mut TypedArraysTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTest_CopyContentsArray_Test {
    pub base: TypedArraysTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTest_CopyContentsArray_Test_vtable {
    pub destroy: unsafe fn(*mut TypedArraysTest_CopyContentsArray_Test),
    pub delete: unsafe fn(*mut TypedArraysTest_CopyContentsArray_Test),
    pub SetUp: unsafe fn(*mut TypedArraysTest_CopyContentsArray_Test),
    pub TearDown: unsafe fn(*mut TypedArraysTest_CopyContentsArray_Test),
    pub TestBody: unsafe fn(*mut TypedArraysTest_CopyContentsArray_Test),
    pub Setup: unsafe fn(*mut TypedArraysTest_CopyContentsArray_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedArraysTest_CopyContentsArray_Test_VTABLE: rt::Const<(
    rt::VTable<TypedArraysTest_CopyContentsArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysTest_CopyContentsArray_Test_vtable {
        destroy: TypedArraysTest_CopyContentsArray_Test::dtor,
        delete: |p0| unsafe {
            TypedArraysTest_CopyContentsArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedArraysTest_CopyContentsArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedArraysTest_CopyContentsArray_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"var a = new Uint8Array([0, 1, 2, 3]);".as_ptr(),
        );
        TypedArraysTest::TestArrayBufferViewContents(this as *mut TypedArraysTest, false);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedArraysTest::ctor(this as *mut TypedArraysTest);
        *(this as *mut *const rt::Table) =
            &raw const TypedArraysTest_CopyContentsArray_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypedArraysTest_CopyContentsArray_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypedArraysTest_CopyContentsArray_Test_test_info_() {
    *TypedArraysTest_CopyContentsArray_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_dbf9);
            string::ctor_0(t_1.p(), c"TypedArraysTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CopyContentsArray".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_TypedArraysTest(),
                SuiteApiResolver::<TypedArraysTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                    123,
                ),
                SuiteApiResolver::<TypedArraysTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                    123,
                ),
                unique_ptr_dbf9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TypedArraysTest_CopyContentsArray_Test>>(
                        TestFactoryImpl::<TypedArraysTest_CopyContentsArray_Test>::internal_new_069e5(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TypedArraysTest_CopyContentsArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedArraysTest::dtor(this as *mut TypedArraysTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTest_CopyContentsView_Test {
    pub base: TypedArraysTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysTest_CopyContentsView_Test_vtable {
    pub destroy: unsafe fn(*mut TypedArraysTest_CopyContentsView_Test),
    pub delete: unsafe fn(*mut TypedArraysTest_CopyContentsView_Test),
    pub SetUp: unsafe fn(*mut TypedArraysTest_CopyContentsView_Test),
    pub TearDown: unsafe fn(*mut TypedArraysTest_CopyContentsView_Test),
    pub TestBody: unsafe fn(*mut TypedArraysTest_CopyContentsView_Test),
    pub Setup: unsafe fn(*mut TypedArraysTest_CopyContentsView_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedArraysTest_CopyContentsView_Test_VTABLE: rt::Const<(
    rt::VTable<TypedArraysTest_CopyContentsView_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysTest_CopyContentsView_Test_vtable {
        destroy: TypedArraysTest_CopyContentsView_Test::dtor,
        delete: |p0| unsafe {
            TypedArraysTest_CopyContentsView_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedArraysTest_CopyContentsView_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedArraysTest_CopyContentsView_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"var b = new ArrayBuffer(6);var c = new Uint8Array(b);c[0] = -1;c[1] = -1;c[2] = 0;c[3] = 1;c[4] = 2;c[5] = 3;var a = new DataView(b, 2);".as_ptr());
        TypedArraysTest::TestArrayBufferViewContents(this as *mut TypedArraysTest, true);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypedArraysTest::ctor(this as *mut TypedArraysTest);
        *(this as *mut *const rt::Table) =
            &raw const TypedArraysTest_CopyContentsView_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypedArraysTest_CopyContentsView_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypedArraysTest_CopyContentsView_Test_test_info_() {
    *TypedArraysTest_CopyContentsView_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cd9c);
        string::ctor_0(t_1.p(), c"TypedArraysTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CopyContentsView".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TypedArraysTest(),
            SuiteApiResolver::<TypedArraysTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver::<TypedArraysTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                128,
            ),
            unique_ptr_cd9c::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TypedArraysTest_CopyContentsView_Test>>(TestFactoryImpl::<
                        TypedArraysTest_CopyContentsView_Test,
                    >::internal_new_f1ac7(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedArraysTest_CopyContentsView_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedArraysTest::dtor(this as *mut TypedArraysTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTest_SpeciesConstructor_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTest_SpeciesConstructor_Test_vtable {
    pub destroy: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesConstructor_Test),
    pub delete: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesConstructor_Test),
    pub SetUp: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesConstructor_Test),
    pub TearDown: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesConstructor_Test),
    pub TestBody: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesConstructor_Test),
    pub Setup:
        unsafe fn(*mut TypedArraysUninitializedTest_SpeciesConstructor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedArraysUninitializedTest_SpeciesConstructor_Test_VTABLE: rt::Const<(
    rt::VTable<TypedArraysUninitializedTest_SpeciesConstructor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysUninitializedTest_SpeciesConstructor_Test_vtable {
        destroy: TypedArraysUninitializedTest_SpeciesConstructor_Test::dtor,
        delete: |p0| unsafe {
            TypedArraysUninitializedTest_SpeciesConstructor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedArraysUninitializedTest_SpeciesConstructor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedArraysUninitializedTest_SpeciesConstructor_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut code: [i8; 29] = const { rt::chars(b"x.constructor = MyTypedArray") };
        TestSpeciesProtector(&raw mut code as *mut i8, true);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const TypedArraysUninitializedTest_SpeciesConstructor_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypedArraysUninitializedTest_SpeciesConstructor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TypedArraysUninitializedTest_SpeciesConstructor_Test_test_info_() {
    *TypedArraysUninitializedTest_SpeciesConstructor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_200f);
        string::ctor_0(t_1.p(), c"TypedArraysUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeciesConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                142,
            ),
            unique_ptr_200f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TypedArraysUninitializedTest_SpeciesConstructor_Test>>(
                    TestFactoryImpl::<TypedArraysUninitializedTest_SpeciesConstructor_Test>::internal_new_97f68(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedArraysUninitializedTest_SpeciesConstructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test_vtable {
    pub destroy: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test),
    pub delete: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test),
    pub SetUp: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test),
    pub TearDown: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test),
    pub TestBody: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test),
    pub Setup: unsafe fn(
        *mut TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test_VTABLE: rt::Const<(
    rt::VTable<TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test_vtable {
        destroy: TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test::dtor,
        delete: |p0| unsafe {
            TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut code: [i8; 71] =
            const { rt::chars(b"Object.defineProperty(x, 'constructor',{get() {return MyTypedArray;}})") };
        TestSpeciesProtector(&raw mut code as *mut i8, true);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test_test_info_() {
    *TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e0f);
        string::ctor_0(t_1.p(), c"TypedArraysUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeciesConstructorAccessor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                147,
            ),
            unique_ptr_9e0f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test>,
                >(TestFactoryImpl::<
                    TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test,
                >::internal_new_249e2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedArraysUninitializedTest_SpeciesConstructorAccessor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTest_SpeciesModified_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTest_SpeciesModified_Test_vtable {
    pub destroy: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesModified_Test),
    pub delete: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesModified_Test),
    pub SetUp: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesModified_Test),
    pub TearDown: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesModified_Test),
    pub TestBody: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesModified_Test),
    pub Setup:
        unsafe fn(*mut TypedArraysUninitializedTest_SpeciesModified_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedArraysUninitializedTest_SpeciesModified_Test_VTABLE: rt::Const<(
    rt::VTable<TypedArraysUninitializedTest_SpeciesModified_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysUninitializedTest_SpeciesModified_Test_vtable {
        destroy: TypedArraysUninitializedTest_SpeciesModified_Test::dtor,
        delete: |p0| unsafe {
            TypedArraysUninitializedTest_SpeciesModified_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedArraysUninitializedTest_SpeciesModified_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedArraysUninitializedTest_SpeciesModified_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut code: [i8; 73] =
            const { rt::chars(b"Object.defineProperty(constructor, Symbol.species, {value:MyTypedArray})") };
        TestSpeciesProtector(&raw mut code as *mut i8, true);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const TypedArraysUninitializedTest_SpeciesModified_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypedArraysUninitializedTest_SpeciesModified_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypedArraysUninitializedTest_SpeciesModified_Test_test_info_() {
    *TypedArraysUninitializedTest_SpeciesModified_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5a10_a5a10);
        string::ctor_0(t_1.p(), c"TypedArraysUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeciesModified".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                153,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                153,
            ),
            __Cr_unique_ptr_5a10_a5a10::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TypedArraysUninitializedTest_SpeciesModified_Test>>(
                    TestFactoryImpl::<TypedArraysUninitializedTest_SpeciesModified_Test>::internal_new_68523(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedArraysUninitializedTest_SpeciesModified_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTest_SpeciesParentConstructor_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTest_SpeciesParentConstructor_Test_vtable {
    pub destroy: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesParentConstructor_Test),
    pub delete: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesParentConstructor_Test),
    pub SetUp: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesParentConstructor_Test),
    pub TearDown: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesParentConstructor_Test),
    pub TestBody: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesParentConstructor_Test),
    pub Setup: unsafe fn(
        *mut TypedArraysUninitializedTest_SpeciesParentConstructor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedArraysUninitializedTest_SpeciesParentConstructor_Test_VTABLE: rt::Const<(
    rt::VTable<TypedArraysUninitializedTest_SpeciesParentConstructor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysUninitializedTest_SpeciesParentConstructor_Test_vtable {
        destroy: TypedArraysUninitializedTest_SpeciesParentConstructor_Test::dtor,
        delete: |p0| unsafe {
            TypedArraysUninitializedTest_SpeciesParentConstructor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedArraysUninitializedTest_SpeciesParentConstructor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedArraysUninitializedTest_SpeciesParentConstructor_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut code: [i8; 49] = const { rt::chars(b"constructor.prototype.constructor = MyTypedArray") };
        TestSpeciesProtector(&raw mut code as *mut i8, true);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const TypedArraysUninitializedTest_SpeciesParentConstructor_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypedArraysUninitializedTest_SpeciesParentConstructor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TypedArraysUninitializedTest_SpeciesParentConstructor_Test_test_info_() {
    *TypedArraysUninitializedTest_SpeciesParentConstructor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c13);
        string::ctor_0(t_1.p(), c"TypedArraysUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeciesParentConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                160,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                160,
            ),
            unique_ptr_6c13::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TypedArraysUninitializedTest_SpeciesParentConstructor_Test>,
                >(TestFactoryImpl::<
                    TypedArraysUninitializedTest_SpeciesParentConstructor_Test,
                >::internal_new_9c237());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedArraysUninitializedTest_SpeciesParentConstructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTest_SpeciesProto_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArraysUninitializedTest_SpeciesProto_Test_vtable {
    pub destroy: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesProto_Test),
    pub delete: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesProto_Test),
    pub SetUp: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesProto_Test),
    pub TearDown: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesProto_Test),
    pub TestBody: unsafe fn(*mut TypedArraysUninitializedTest_SpeciesProto_Test),
    pub Setup:
        unsafe fn(*mut TypedArraysUninitializedTest_SpeciesProto_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypedArraysUninitializedTest_SpeciesProto_Test_VTABLE: rt::Const<(
    rt::VTable<TypedArraysUninitializedTest_SpeciesProto_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedArraysUninitializedTest_SpeciesProto_Test_vtable {
        destroy: TypedArraysUninitializedTest_SpeciesProto_Test::dtor,
        delete: |p0| unsafe {
            TypedArraysUninitializedTest_SpeciesProto_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TypedArraysUninitializedTest_SpeciesProto_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypedArraysUninitializedTest_SpeciesProto_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut code: [i8; 37] = const { rt::chars(b"x.__proto__ = MyTypedArray.prototype") };
        TestSpeciesProtector(&raw mut code as *mut i8, false);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const TypedArraysUninitializedTest_SpeciesProto_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypedArraysUninitializedTest_SpeciesProto_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypedArraysUninitializedTest_SpeciesProto_Test_test_info_() {
    *TypedArraysUninitializedTest_SpeciesProto_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e497);
        string::ctor_0(t_1.p(), c"TypedArraysUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpeciesProto".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                165,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/typedarrays-unittest.cc".as_ptr(),
                165,
            ),
            unique_ptr_e497::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TypedArraysUninitializedTest_SpeciesProto_Test>>(
                    TestFactoryImpl::<TypedArraysUninitializedTest_SpeciesProto_Test>::internal_new_e7497(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypedArraysUninitializedTest_SpeciesProto_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}
