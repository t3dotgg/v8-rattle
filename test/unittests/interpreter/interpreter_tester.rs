// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/interpreter-tester.cc, test/unittests/interpreter/interpreter-tester.h

use crate::builtin_definitions::builtin;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_primitive::new_string_type;
use crate::include::v8_script::Script;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{
    BinaryOperationFeedback, BinaryOperationFeedback_Type, CompareOperationFeedback, CompareOperationFeedback_Type,
    allocation_type,
};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::feedback_vector::FeedbackMetadata;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::internal_Tagged_351e1;
use crate::src::objects::union::{JSAny, Union_ScopeInfo_5fcd};
use crate::src::parsing::token::Token_Value;

pub unsafe fn CallInterpreter(isolate: *mut Isolate, function: DirectHandle<JSFunction>) -> MaybeDirectHandle<Object> {
    MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    ))
}

impl InterpreterTester {
    pub unsafe fn ctor_MaybeHandle_BytecodeArray(
        this: *mut Self,
        isolate: *mut Isolate,
        source: *const i8,
        bytecode: MaybeHandle<BytecodeArray>,
        feedback_metadata: MaybeHandle<FeedbackMetadata>,
        filter: *const i8,
    ) {
        (*this).vptr = &raw const InterpreterTester_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).source_ = source;
        (*this).bytecode_ = bytecode;
        (*this).feedback_metadata_ = feedback_metadata;
    }

    pub unsafe fn ctor_Handle_BytecodeArray(
        this: *mut Self,
        isolate: *mut Isolate,
        bytecode: Handle<BytecodeArray>,
        feedback_metadata: MaybeHandle<FeedbackMetadata>,
        filter: *const i8,
    ) {
        Self::ctor_MaybeHandle_BytecodeArray(
            this,
            isolate,
            std::ptr::null::<i8>(),
            MaybeHandle::<BytecodeArray>::new_T_39::<BytecodeArray>(bytecode),
            feedback_metadata,
            filter,
        );
    }

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, source: *const i8, filter: *const i8) {
        Self::ctor_MaybeHandle_BytecodeArray(
            this,
            isolate,
            source,
            MaybeHandle::<BytecodeArray>::new(),
            MaybeHandle::<FeedbackMetadata>::new(),
            filter,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const InterpreterTester_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn CheckThrowsReturnMessage(this: *mut Self) -> Local<Message> {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, (*this).isolate_ as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(try_catch);
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
        Self::GetCallable(&raw mut callable, this);
        let no_result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(
            InterpreterCallableUndefinedReceiver::call(&raw mut callable),
        );
        rt::check!(Isolate::has_exception((*this).isolate_), V8_Fatal, c"isolate_->has_exception()");
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(no_result.is_null(), V8_Fatal, c"no_result.is_null()");
        rt::check!(!TryCatch::Message(try_catch).base.base.IsEmpty(), V8_Fatal, c"!try_catch.Message().IsEmpty()");
        TryCatch::Message(try_catch)
    }

    pub unsafe fn NewObject(script: *const i8) -> Handle<JSAny> {
        internal_Cast_T_SourceLocation_520_d4b93::<Object, JSAny>(
            Utils::OpenHandle_Data_ptr(Local::<Value>::op_deref(&CompileRun(script)) as *const Data, false),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn GetName(isolate: *mut Isolate, name: *const i8) -> DirectHandle<String_> {
        let result = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                name,
                allocation_type::kYoung,
            ),
        );
        DirectHandle::<String_>::new_T_669::<InternalizedString>(StringTable::LookupString(
            Isolate::string_table(isolate),
            isolate,
            result,
        ))
    }

    pub unsafe fn SourceForBody(ret: *mut basic_string<i8>, body: *const i8) {
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"function ".as_ptr(), {
                                Self::function_name(t_4.p());
                                t_4.live()
                            });
                            t_3.live()
                        },
                        c"() {\n".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_5.p(), body, rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c"\n}".as_ptr());
        }
    }

    pub unsafe fn function_name(ret: *mut basic_string<i8>) {
        <basic_string<i8>>::ctor_0(ret, InterpreterTester_kFunctionName.p() as *const i8, rt::zeroed!(allocator<i8>));
    }
}

pub static InterpreterTester_kFunctionName: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"f"));

impl InterpreterTester {
    pub unsafe fn GetEmbeddedFeedback_BinaryOperationFeedback(
        this: *mut Self,
        token: Token_Value,
        bytecode_offset: usize,
        feedback_value_offset: i32,
    ) -> BinaryOperationFeedback_Type {
        let bytecode_array = (*this).bytecode_.ToHandleChecked();
        let feedback_index = BytecodeArray::get(
            bytecode_array.internal_op_arrow_const_e867b().op_arrow(),
            (bytecode_offset as i32).wrapping_add(feedback_value_offset),
        );
        BinaryOperationFeedback::DecodeTypeIndex(feedback_index)
    }

    pub unsafe fn GetEmbeddedFeedback_CompareOperationFeedback(
        this: *mut Self,
        token: Token_Value,
        bytecode_offset: usize,
        feedback_value_offset: i32,
    ) -> CompareOperationFeedback_Type {
        let bytecode_array = (*this).bytecode_.ToHandleChecked();
        let feedback_index = BytecodeArray::get(
            bytecode_array.internal_op_arrow_const_e867b().op_arrow(),
            (bytecode_offset as i32).wrapping_add(feedback_value_offset),
        );
        CompareOperationFeedback::DecodeTypeIndex(feedback_index)
    }
}

pub unsafe fn CallInterpreter_DirectHandle_Object(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::new()];
    Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        receiver,
        base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(&raw mut arguments as *const DirectHandle<Object>, 0),
    )
}

pub unsafe fn CallInterpreter_Handle_Object_6bc9(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object>,
    args: Handle<Object>,
    args_5: Handle<Object>,
    args_6: Handle<Object>,
    args_7: Handle<Object>,
    args_8: Handle<Object>,
    args_9: Handle<Object>,
    args_10: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object>; 8] = [
        DirectHandle::<Object>::internal_new_T_674_f08ef(args),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_5),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_6),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_7),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_8),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_9),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_10),
        DirectHandle::<Object>::new(),
    ];
    Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        receiver,
        base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(&raw mut arguments as *const DirectHandle<Object>, 7),
    )
}

pub unsafe fn CallInterpreter_Handle_Object_c4e4(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object>,
    args: Handle<Object>,
    args_5: Handle<Object>,
    args_6: Handle<Object>,
    args_7: Handle<Object>,
    args_8: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object>; 6] = [
        DirectHandle::<Object>::internal_new_T_674_f08ef(args),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_5),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_6),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_7),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_8),
        DirectHandle::<Object>::new(),
    ];
    Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        receiver,
        base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(&raw mut arguments as *const DirectHandle<Object>, 5),
    )
}

pub unsafe fn CallInterpreter_Handle_Object_1e35(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object>,
    args: Handle<Object>,
    args_5: Handle<Object>,
    args_6: Handle<Object>,
    args_7: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object>; 5] = [
        DirectHandle::<Object>::internal_new_T_674_f08ef(args),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_5),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_6),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_7),
        DirectHandle::<Object>::new(),
    ];
    Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        receiver,
        base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(&raw mut arguments as *const DirectHandle<Object>, 4),
    )
}

pub unsafe fn CallInterpreter_Handle_Object_20c5(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object>,
    args: Handle<Object>,
    args_5: Handle<Object>,
    args_6: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object>; 4] = [
        DirectHandle::<Object>::internal_new_T_674_f08ef(args),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_5),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_6),
        DirectHandle::<Object>::new(),
    ];
    Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        receiver,
        base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(&raw mut arguments as *const DirectHandle<Object>, 3),
    )
}

pub unsafe fn CallInterpreter_Handle_Object_Handle_Object(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object>,
    args: Handle<Object>,
    args_5: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object>; 3] = [
        DirectHandle::<Object>::internal_new_T_674_f08ef(args),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_5),
        DirectHandle::<Object>::new(),
    ];
    Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        receiver,
        base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(&raw mut arguments as *const DirectHandle<Object>, 2),
    )
}

pub unsafe fn CallInterpreter_Handle_Object(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object>,
    args: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object>; 2] =
        [DirectHandle::<Object>::internal_new_T_674_f08ef(args), DirectHandle::<Object>::new()];
    Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        receiver,
        base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(&raw mut arguments as *const DirectHandle<Object>, 1),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallable_vtable {
    pub destroy: unsafe fn(*mut InterpreterCallable),
    pub delete: unsafe fn(*mut InterpreterCallable),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallable {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub function_: Handle<JSFunction>,
}

pub static InterpreterCallable_VTABLE: rt::Const<(rt::VTable<InterpreterCallable_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InterpreterCallable_vtable {
            destroy: InterpreterCallable::dtor,
            delete: |p0| unsafe {
                InterpreterCallable::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallable_Handle_Object_c7d7_vtable {
    pub destroy: unsafe fn(*mut InterpreterCallable_Handle_Object_c7d7),
    pub delete: unsafe fn(*mut InterpreterCallable_Handle_Object_c7d7),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallable_Handle_Object_c7d7 {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub function_: Handle<JSFunction>,
}

pub static InterpreterCallable_Handle_Object_c7d7_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallable_Handle_Object_c7d7_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallable_Handle_Object_c7d7_vtable {
        destroy: InterpreterCallable_Handle_Object_c7d7::dtor,
        delete: |p0| unsafe {
            InterpreterCallable_Handle_Object_c7d7::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallable_Handle_Object_eff9_vtable {
    pub destroy: unsafe fn(*mut InterpreterCallable_Handle_Object_eff9),
    pub delete: unsafe fn(*mut InterpreterCallable_Handle_Object_eff9),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallable_Handle_Object_eff9 {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub function_: Handle<JSFunction>,
}

pub static InterpreterCallable_Handle_Object_eff9_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallable_Handle_Object_eff9_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallable_Handle_Object_eff9_vtable {
        destroy: InterpreterCallable_Handle_Object_eff9::dtor,
        delete: |p0| unsafe {
            InterpreterCallable_Handle_Object_eff9::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallable_Handle_Object_e5f4_vtable {
    pub destroy: unsafe fn(*mut InterpreterCallable_Handle_Object_e5f4),
    pub delete: unsafe fn(*mut InterpreterCallable_Handle_Object_e5f4),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallable_Handle_Object_e5f4 {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub function_: Handle<JSFunction>,
}

pub static InterpreterCallable_Handle_Object_e5f4_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallable_Handle_Object_e5f4_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallable_Handle_Object_e5f4_vtable {
        destroy: InterpreterCallable_Handle_Object_e5f4::dtor,
        delete: |p0| unsafe {
            InterpreterCallable_Handle_Object_e5f4::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallable_Handle_Object_41f7_vtable {
    pub destroy: unsafe fn(*mut InterpreterCallable_Handle_Object_41f7),
    pub delete: unsafe fn(*mut InterpreterCallable_Handle_Object_41f7),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallable_Handle_Object_41f7 {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub function_: Handle<JSFunction>,
}

pub static InterpreterCallable_Handle_Object_41f7_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallable_Handle_Object_41f7_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallable_Handle_Object_41f7_vtable {
        destroy: InterpreterCallable_Handle_Object_41f7::dtor,
        delete: |p0| unsafe {
            InterpreterCallable_Handle_Object_41f7::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallable_Handle_Object_Handle_Object_vtable {
    pub destroy: unsafe fn(*mut InterpreterCallable_Handle_Object_Handle_Object),
    pub delete: unsafe fn(*mut InterpreterCallable_Handle_Object_Handle_Object),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallable_Handle_Object_Handle_Object {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub function_: Handle<JSFunction>,
}

pub static InterpreterCallable_Handle_Object_Handle_Object_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallable_Handle_Object_Handle_Object_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallable_Handle_Object_Handle_Object_vtable {
        destroy: InterpreterCallable_Handle_Object_Handle_Object::dtor,
        delete: |p0| unsafe {
            InterpreterCallable_Handle_Object_Handle_Object::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallable_Handle_Object_vtable {
    pub destroy: unsafe fn(*mut InterpreterCallable_Handle_Object),
    pub delete: unsafe fn(*mut InterpreterCallable_Handle_Object),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallable_Handle_Object {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub function_: Handle<JSFunction>,
}

pub static InterpreterCallable_Handle_Object_VTABLE: rt::Const<
    (rt::VTable<InterpreterCallable_Handle_Object_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallable_Handle_Object_vtable {
        destroy: InterpreterCallable_Handle_Object::dtor,
        delete: |p0| unsafe {
            InterpreterCallable_Handle_Object::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl InterpreterCallable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const InterpreterCallable_VTABLE.0.0.slots as *const rt::Table,
            isolate_: isolate,
            function_: function,
        }
    }
}

impl InterpreterCallable_Handle_Object_c7d7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const InterpreterCallable_Handle_Object_c7d7_VTABLE.0.0.slots as *const rt::Table,
            isolate_: isolate,
            function_: function,
        }
    }
}

impl InterpreterCallable_Handle_Object_eff9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const InterpreterCallable_Handle_Object_eff9_VTABLE.0.0.slots as *const rt::Table,
            isolate_: isolate,
            function_: function,
        }
    }
}

impl InterpreterCallable_Handle_Object_e5f4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const InterpreterCallable_Handle_Object_e5f4_VTABLE.0.0.slots as *const rt::Table,
            isolate_: isolate,
            function_: function,
        }
    }
}

impl InterpreterCallable_Handle_Object_41f7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const InterpreterCallable_Handle_Object_41f7_VTABLE.0.0.slots as *const rt::Table,
            isolate_: isolate,
            function_: function,
        }
    }
}

impl InterpreterCallable_Handle_Object_Handle_Object {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const InterpreterCallable_Handle_Object_Handle_Object_VTABLE.0.0.slots as *const rt::Table,
            isolate_: isolate,
            function_: function,
        }
    }
}

impl InterpreterCallable_Handle_Object {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const InterpreterCallable_Handle_Object_VTABLE.0.0.slots as *const rt::Table,
            isolate_: isolate,
            function_: function,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiver {
    pub base: InterpreterCallable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiver_vtable {
    pub destroy: unsafe fn(*mut InterpreterCallableUndefinedReceiver),
    pub delete: unsafe fn(*mut InterpreterCallableUndefinedReceiver),
}

impl rt::Destroy for InterpreterCallableUndefinedReceiver {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterCallableUndefinedReceiver) {
        InterpreterCallableUndefinedReceiver::dtor(this)
    }
}

pub static InterpreterCallableUndefinedReceiver_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableUndefinedReceiver_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableUndefinedReceiver_vtable {
        destroy: InterpreterCallableUndefinedReceiver::dtor,
        delete: |p0| unsafe {
            InterpreterCallableUndefinedReceiver::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl InterpreterCallableUndefinedReceiver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterCallable::dtor(this as *mut InterpreterCallable); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallable::new(isolate, function) };
        this.base.vptr = &raw const InterpreterCallableUndefinedReceiver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> MaybeHandle<Object> {
        CallInterpreter_DirectHandle_Object(
            (*this).base.isolate_,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).base.function_),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory((*this).base.isolate_) as *mut FactoryBase<Factory>
                ),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiver_Handle_Object_e599 {
    pub base: InterpreterCallable_Handle_Object_eff9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiver_Handle_Object_e599_vtable {
    pub destroy: unsafe fn(*mut InterpreterCallableUndefinedReceiver_Handle_Object_e599),
    pub delete: unsafe fn(*mut InterpreterCallableUndefinedReceiver_Handle_Object_e599),
}

pub static InterpreterCallableUndefinedReceiver_Handle_Object_e599_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableUndefinedReceiver_Handle_Object_e599_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableUndefinedReceiver_Handle_Object_e599_vtable {
        destroy: InterpreterCallableUndefinedReceiver_Handle_Object_e599::dtor,
        delete: |p0| unsafe {
            InterpreterCallableUndefinedReceiver_Handle_Object_e599::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl InterpreterCallableUndefinedReceiver_Handle_Object_e599 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCallable_Handle_Object_eff9::dtor(this as *mut InterpreterCallable_Handle_Object_eff9);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallable_Handle_Object_eff9::new(isolate, function) };
        this.base.vptr =
            &raw const InterpreterCallableUndefinedReceiver_Handle_Object_e599_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        args: Handle<Object>,
        args_2: Handle<Object>,
        args_3: Handle<Object>,
        args_4: Handle<Object>,
        args_5: Handle<Object>,
    ) -> MaybeHandle<Object> {
        CallInterpreter_Handle_Object_c4e4(
            (*this).base.isolate_,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).base.function_),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory((*this).base.isolate_) as *mut FactoryBase<Factory>
                ),
            ),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiver_Handle_Object_7bc5 {
    pub base: InterpreterCallable_Handle_Object_e5f4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiver_Handle_Object_7bc5_vtable {
    pub destroy: unsafe fn(*mut InterpreterCallableUndefinedReceiver_Handle_Object_7bc5),
    pub delete: unsafe fn(*mut InterpreterCallableUndefinedReceiver_Handle_Object_7bc5),
}

pub static InterpreterCallableUndefinedReceiver_Handle_Object_7bc5_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableUndefinedReceiver_Handle_Object_7bc5_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableUndefinedReceiver_Handle_Object_7bc5_vtable {
        destroy: InterpreterCallableUndefinedReceiver_Handle_Object_7bc5::dtor,
        delete: |p0| unsafe {
            InterpreterCallableUndefinedReceiver_Handle_Object_7bc5::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl InterpreterCallableUndefinedReceiver_Handle_Object_7bc5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCallable_Handle_Object_e5f4::dtor(this as *mut InterpreterCallable_Handle_Object_e5f4);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallable_Handle_Object_e5f4::new(isolate, function) };
        this.base.vptr =
            &raw const InterpreterCallableUndefinedReceiver_Handle_Object_7bc5_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        args: Handle<Object>,
        args_2: Handle<Object>,
        args_3: Handle<Object>,
        args_4: Handle<Object>,
    ) -> MaybeHandle<Object> {
        CallInterpreter_Handle_Object_1e35(
            (*this).base.isolate_,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).base.function_),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory((*this).base.isolate_) as *mut FactoryBase<Factory>
                ),
            ),
            args,
            args_2,
            args_3,
            args_4,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiver_Handle_Object_aa7c {
    pub base: InterpreterCallable_Handle_Object_41f7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiver_Handle_Object_aa7c_vtable {
    pub destroy: unsafe fn(*mut InterpreterCallableUndefinedReceiver_Handle_Object_aa7c),
    pub delete: unsafe fn(*mut InterpreterCallableUndefinedReceiver_Handle_Object_aa7c),
}

pub static InterpreterCallableUndefinedReceiver_Handle_Object_aa7c_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableUndefinedReceiver_Handle_Object_aa7c_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableUndefinedReceiver_Handle_Object_aa7c_vtable {
        destroy: InterpreterCallableUndefinedReceiver_Handle_Object_aa7c::dtor,
        delete: |p0| unsafe {
            InterpreterCallableUndefinedReceiver_Handle_Object_aa7c::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl InterpreterCallableUndefinedReceiver_Handle_Object_aa7c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCallable_Handle_Object_41f7::dtor(this as *mut InterpreterCallable_Handle_Object_41f7);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallable_Handle_Object_41f7::new(isolate, function) };
        this.base.vptr =
            &raw const InterpreterCallableUndefinedReceiver_Handle_Object_aa7c_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        args: Handle<Object>,
        args_2: Handle<Object>,
        args_3: Handle<Object>,
    ) -> MaybeHandle<Object> {
        CallInterpreter_Handle_Object_20c5(
            (*this).base.isolate_,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).base.function_),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory((*this).base.isolate_) as *mut FactoryBase<Factory>
                ),
            ),
            args,
            args_2,
            args_3,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiver_Handle_Object_Handle_Object {
    pub base: InterpreterCallable_Handle_Object_Handle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiver_Handle_Object_Handle_Object_vtable {
    pub destroy: unsafe fn(*mut InterpreterCallableUndefinedReceiver_Handle_Object_Handle_Object),
    pub delete: unsafe fn(*mut InterpreterCallableUndefinedReceiver_Handle_Object_Handle_Object),
}

pub static InterpreterCallableUndefinedReceiver_Handle_Object_Handle_Object_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableUndefinedReceiver_Handle_Object_Handle_Object_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableUndefinedReceiver_Handle_Object_Handle_Object_vtable {
        destroy: InterpreterCallableUndefinedReceiver_Handle_Object_Handle_Object::dtor,
        delete: |p0| unsafe {
            InterpreterCallableUndefinedReceiver_Handle_Object_Handle_Object::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl InterpreterCallableUndefinedReceiver_Handle_Object_Handle_Object {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCallable_Handle_Object_Handle_Object::dtor(
            this as *mut InterpreterCallable_Handle_Object_Handle_Object,
        );
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallable_Handle_Object_Handle_Object::new(isolate, function) };
        this.base.vptr = &raw const InterpreterCallableUndefinedReceiver_Handle_Object_Handle_Object_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: Handle<Object>, args_2: Handle<Object>) -> MaybeHandle<Object> {
        CallInterpreter_Handle_Object_Handle_Object(
            (*this).base.isolate_,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).base.function_),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory((*this).base.isolate_) as *mut FactoryBase<Factory>
                ),
            ),
            args,
            args_2,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiver_Handle_Object {
    pub base: InterpreterCallable_Handle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiver_Handle_Object_vtable {
    pub destroy: unsafe fn(*mut InterpreterCallableUndefinedReceiver_Handle_Object),
    pub delete: unsafe fn(*mut InterpreterCallableUndefinedReceiver_Handle_Object),
}

pub static InterpreterCallableUndefinedReceiver_Handle_Object_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableUndefinedReceiver_Handle_Object_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableUndefinedReceiver_Handle_Object_vtable {
        destroy: InterpreterCallableUndefinedReceiver_Handle_Object::dtor,
        delete: |p0| unsafe {
            InterpreterCallableUndefinedReceiver_Handle_Object::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl InterpreterCallableUndefinedReceiver_Handle_Object {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCallable_Handle_Object::dtor(this as *mut InterpreterCallable_Handle_Object);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallable_Handle_Object::new(isolate, function) };
        this.base.vptr =
            &raw const InterpreterCallableUndefinedReceiver_Handle_Object_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: Handle<Object>) -> MaybeHandle<Object> {
        CallInterpreter_Handle_Object(
            (*this).base.isolate_,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).base.function_),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory((*this).base.isolate_) as *mut FactoryBase<Factory>
                ),
            ),
            args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableWithReceiver {
    pub base: InterpreterCallable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableWithReceiver_vtable {
    pub destroy: unsafe fn(*mut InterpreterCallableWithReceiver),
    pub delete: unsafe fn(*mut InterpreterCallableWithReceiver),
}

pub static InterpreterCallableWithReceiver_VTABLE: rt::Const<(rt::VTable<InterpreterCallableWithReceiver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InterpreterCallableWithReceiver_vtable {
            destroy: InterpreterCallableWithReceiver::dtor,
            delete: |p0| unsafe {
                InterpreterCallableWithReceiver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl InterpreterCallableWithReceiver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterCallable::dtor(this as *mut InterpreterCallable); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallable::new(isolate, function) };
        this.base.vptr = &raw const InterpreterCallableWithReceiver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, receiver: DirectHandle<Object>) -> MaybeHandle<Object> {
        CallInterpreter_DirectHandle_Object(
            (*this).base.isolate_,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).base.function_),
            receiver,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableWithReceiver_Handle_Object_fe05 {
    pub base: InterpreterCallable_Handle_Object_c7d7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableWithReceiver_Handle_Object_fe05_vtable {
    pub destroy: unsafe fn(*mut InterpreterCallableWithReceiver_Handle_Object_fe05),
    pub delete: unsafe fn(*mut InterpreterCallableWithReceiver_Handle_Object_fe05),
}

pub static InterpreterCallableWithReceiver_Handle_Object_fe05_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableWithReceiver_Handle_Object_fe05_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableWithReceiver_Handle_Object_fe05_vtable {
        destroy: InterpreterCallableWithReceiver_Handle_Object_fe05::dtor,
        delete: |p0| unsafe {
            InterpreterCallableWithReceiver_Handle_Object_fe05::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl InterpreterCallableWithReceiver_Handle_Object_fe05 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCallable_Handle_Object_c7d7::dtor(this as *mut InterpreterCallable_Handle_Object_c7d7);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallable_Handle_Object_c7d7::new(isolate, function) };
        this.base.vptr =
            &raw const InterpreterCallableWithReceiver_Handle_Object_fe05_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        receiver: DirectHandle<Object>,
        args: Handle<Object>,
        args_3: Handle<Object>,
        args_4: Handle<Object>,
        args_5: Handle<Object>,
        args_6: Handle<Object>,
        args_7: Handle<Object>,
        args_8: Handle<Object>,
    ) -> MaybeHandle<Object> {
        CallInterpreter_Handle_Object_6bc9(
            (*this).base.isolate_,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).base.function_),
            receiver,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        )
    }
}

#[inline]
pub unsafe fn CompileRun(source: *const i8) -> Local<Value> {
    let isolate = crate::include::v8_isolate::Isolate::GetCurrent();
    let context = crate::include::v8_isolate::Isolate::GetCurrentContext(isolate);
    let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
        context,
        MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
            &mut crate::include::v8_primitive::String_::NewFromUtf8(isolate, source, new_string_type::kNormal, -1),
        ),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const script), context))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTester_vtable {
    pub destroy: unsafe fn(*mut InterpreterTester),
    pub delete: unsafe fn(*mut InterpreterTester),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTester {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub source_: *const i8,
    pub bytecode_: MaybeHandle<BytecodeArray>,
    pub feedback_metadata_: MaybeHandle<FeedbackMetadata>,
}

impl rt::Destroy for InterpreterTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterTester) { InterpreterTester::dtor(this) }
}

pub static InterpreterTester_VTABLE: rt::Const<(rt::VTable<InterpreterTester_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InterpreterTester_vtable {
            destroy: InterpreterTester::dtor,
            delete: |p0| unsafe {
                InterpreterTester::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl InterpreterTester {
    #[inline]
    pub unsafe fn GetCallable(ret: *mut InterpreterCallableUndefinedReceiver, this: *mut Self) {
        *ret = InterpreterCallableUndefinedReceiver::new((*this).isolate_, Self::GetBytecodeFunction::<0>(this));
    }

    #[inline]
    pub unsafe fn GetCallable_Handle_Object_7c4f(
        ret: *mut InterpreterCallableUndefinedReceiver_Handle_Object_e599,
        this: *mut Self,
    ) {
        *ret = InterpreterCallableUndefinedReceiver_Handle_Object_e599::new(
            (*this).isolate_,
            Self::GetBytecodeFunction::<5>(this),
        );
    }

    #[inline]
    pub unsafe fn GetCallable_Handle_Object_f317(
        ret: *mut InterpreterCallableUndefinedReceiver_Handle_Object_7bc5,
        this: *mut Self,
    ) {
        *ret = InterpreterCallableUndefinedReceiver_Handle_Object_7bc5::new(
            (*this).isolate_,
            Self::GetBytecodeFunction::<4>(this),
        );
    }

    #[inline]
    pub unsafe fn GetCallable_Handle_Object_9e5b(
        ret: *mut InterpreterCallableUndefinedReceiver_Handle_Object_aa7c,
        this: *mut Self,
    ) {
        *ret = InterpreterCallableUndefinedReceiver_Handle_Object_aa7c::new(
            (*this).isolate_,
            Self::GetBytecodeFunction::<3>(this),
        );
    }

    #[inline]
    pub unsafe fn GetCallable_Handle_Object_Handle_Object(
        ret: *mut InterpreterCallableUndefinedReceiver_Handle_Object_Handle_Object,
        this: *mut Self,
    ) {
        *ret = InterpreterCallableUndefinedReceiver_Handle_Object_Handle_Object::new(
            (*this).isolate_,
            Self::GetBytecodeFunction::<2>(this),
        );
    }

    #[inline]
    pub unsafe fn GetCallable_Handle_Object(
        ret: *mut InterpreterCallableUndefinedReceiver_Handle_Object,
        this: *mut Self,
    ) {
        *ret = InterpreterCallableUndefinedReceiver_Handle_Object::new(
            (*this).isolate_,
            Self::GetBytecodeFunction::<1>(this),
        );
    }

    #[inline]
    pub unsafe fn GetCallableWithReceiver(ret: *mut InterpreterCallableWithReceiver, this: *mut Self) {
        *ret = InterpreterCallableWithReceiver::new((*this).isolate_, Self::GetBytecodeFunction::<0>(this));
    }

    #[inline]
    pub unsafe fn GetCallableWithReceiver_Handle_Object_39da(
        ret: *mut InterpreterCallableWithReceiver_Handle_Object_fe05,
        this: *mut Self,
    ) {
        *ret = InterpreterCallableWithReceiver_Handle_Object_fe05::new(
            (*this).isolate_,
            Self::GetBytecodeFunction::<7>(this),
        );
    }

    #[inline]
    pub unsafe fn HasFeedbackMetadata(this: *mut Self) -> bool { !(*this).feedback_metadata_.base.is_null() }

    #[inline]
    pub unsafe fn GetBytecodeFunction<const N: i32>(this: *mut Self) -> Handle<JSFunction> {
        let isolate = (*this).isolate_ as *mut crate::include::v8_isolate::Isolate;
        let function: Handle<JSFunction>;
        let mut is_compiled_scope: IsCompiledScope;
        if !(*this).source_.is_null() {
            CompileRun((*this).source_);
            let context = crate::include::v8_isolate::Isolate::GetCurrentContext(isolate);
            let api_function = Local::<Function>::v8_Cast_T_416_d5435::<Value>(MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    Local::<crate::include::v8_object::Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                        &raw const context,
                    ))),
                    context,
                    Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(MaybeLocal::<
                        crate::include::v8_primitive::String_,
                    >::ToLocalChecked(
                        &mut crate::include::v8_primitive::String_::NewFromUtf8(
                            isolate,
                            InterpreterTester_kFunctionName.p() as *const i8,
                            new_string_type::kNormal,
                            -1,
                        ),
                    )),
                ),
            ));
            function = internal_Cast_T_SourceLocation_520_d4b93::<JSReceiver, JSFunction>(
                Utils::OpenHandle_Function_ptr(Local::<Function>::op_deref(&raw const api_function), false),
                SourceLocation::CurrentIfDebug(),
            );
            is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
                JSFunction::shared(function.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                (*this).isolate_,
            );
        } else {
            let arg_count: i32 = N;
            let mut source = rt::room!(basic_string<i8>);
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"(function ".as_ptr(), {
                    Self::function_name(t_2.p());
                    t_2.live()
                });
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    &raw mut source,
                    t_1.live(),
                    c"(".as_ptr(),
                );
            }
            let _source = rt::guard(&raw mut source);
            for i in 0..arg_count {
                <basic_string<i8>>::op_add_assign_i8_ptr(
                    &raw mut source,
                    if i == 0 { c"a".as_ptr() } else { c", a".as_ptr() },
                );
            }
            <basic_string<i8>>::op_add_assign_i8_ptr(&raw mut source, c"){})".as_ptr());
            function = internal_Cast_T_SourceLocation_520_d4b93::<JSReceiver, JSFunction>(
                Utils::OpenHandle_Function_ptr(
                    Local::<Function>::op_deref(&Local::<Function>::v8_Cast_T_416_d5435::<Value>(CompileRun(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const source),
                    ))),
                    false,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            JSFunction::UpdateCode(
                function.internal_op_arrow_const_e867b().op_arrow(),
                (*this).isolate_,
                Builtins::code_handle(Isolate::builtins((*this).isolate_), builtin::InterpreterEntryTrampoline)
                    .internal_op_deref_const_a21ff(),
                UPDATE_WRITE_BARRIER,
            );
            is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
                JSFunction::shared(function.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                (*this).isolate_,
            );
        }
        if !(*this).bytecode_.base.is_null() {
            SharedFunctionInfo::overwrite_bytecode_array(
                JSFunction::shared(function.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                (*this).bytecode_.ToHandleChecked().internal_op_deref_const_a21ff(),
            );
            is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
                JSFunction::shared(function.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                (*this).isolate_,
            );
        }
        if Self::HasFeedbackMetadata(this) {
            JSFunction::set_raw_feedback_cell(
                function.internal_op_arrow_const_e867b().op_arrow(),
                FactoryBase::<Factory>::internal_many_closures_cell_60126(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                )
                .internal_op_deref_const_a21ff(),
                UPDATE_WRITE_BARRIER,
            );
            // Set the raw feedback metadata to circumvent checks that we are not
            // overwriting existing metadata.
            SharedFunctionInfo::set_raw_outer_scope_info_or_feedback_metadata(
                JSFunction::shared(function.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                <internal_Tagged_351e1<Union_ScopeInfo_5fcd>>::internal_new_T_674_418ab::<FeedbackMetadata>(
                    (*this).feedback_metadata_.ToHandleChecked().internal_op_deref_const_a21ff(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            JSFunction::EnsureFeedbackVector(
                (*this).isolate_,
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(function),
                &raw mut is_compiled_scope,
            );
        }
        function
    }
}
