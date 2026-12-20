// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-console.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_callbacks::{LogEventStatus, kEnd, kLog, kStart};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{
    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b,
    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69,
};
use crate::src::builtins::builtins::{Builtin, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{allocation_type, kDontAdapt, language_mode, new_js_object_type};
use crate::src::copies::base::logging::CmpEQImpl_Enum_i32;
use crate::src::copies::lib::stack::__Cr_stack_State_3e492;
use crate::src::debug::debug::Debug;
use crate::src::debug::interface_types::{ConsoleCallArguments, ConsoleContext, ConsoleDelegate};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_Context, DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_Map, DirectHandle_Name,
    DirectHandle_NativeContext, DirectHandle_Object, DirectHandle_SharedFunctionInfo, DirectHandle_String_,
    HandleScope, Handle_JSFunction, Handle_Object, Handle_String_, direct_handle_String_,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_String_;
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::{Cast_Smi_Object_Tagged, Cast_String__Object_Handle, Cast_String__Object_Tagged};
use crate::src::objects::contexts::Context;
use crate::src::objects::function_kind::function_kind;
use crate::src::objects::heap_object::{IsNativeContext_Tagged_HeapObject, IsString, IsSymbol};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::property_details::NONE;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

// 2.2 Formatter(args) [https://console.spec.whatwg.org/#formatter]
//
// This implements the formatter operation defined in the Console
// specification to the degree that it makes sense for V8.  That
// means we primarily deal with %s, %i, %f, and %d, and any side
// effects caused by the type conversions, and we preserve the %o,
// %c, and %O specifiers and their parameters unchanged, and instead
// leave it to the debugger front-end to make sense of those.
//
// Chrome also supports the non-standard bypass format specifier %_
// which just skips over the parameter.
//
// This implementation updates the |args| in-place with the results
// from the conversion.
//
// The |index| describes the position of the format string within,
// |args| (starting with 1, since |args| also includes the receiver),
// which is different for example in case of `console.log` where it
// is 1 compared to `console.assert` where it is 2.
pub unsafe fn Formatter(isolate: *mut Isolate, args: *mut BuiltinArguments, mut index: i32) -> bool {
    if (*args).length() < index.wrapping_add(2) || !IsString(BuiltinArguments::op_index(args, index)) {
        return true;
    }
    let mut states = __Cr_stack_State_3e492::new();
    let _states = rt::guard(&raw mut states);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let percent = FactoryBase_Factory::percent_sign_string(Isolate::factory(isolate) as *mut FactoryBase_Factory);
    __Cr_stack_State_3e492::push(
        &raw mut states,
        &mut Formatter_State { str_: BuiltinArguments::at_String_(args, index), off: 0 },
    );
    index = index.wrapping_add(1);
    while !__Cr_stack_State_3e492::empty(&raw const states) && index < (*args).length() {
        let state: *mut Formatter_State = __Cr_stack_State_3e492::top(&raw mut states);
        (*state).off = String_::IndexOf(
            isolate,
            DirectHandle_String_::new_String_((*state).str_),
            DirectHandle_String_::new_InternalizedString(percent),
            (*state).off as u32,
        );
        if (*state).off < 0
            || (*state).off == (String_::length((*state).str_.op_arrow().op_arrow()) as i32).wrapping_sub(1)
        {
            __Cr_stack_State_3e492::pop(&raw mut states);
            continue;
        }
        let mut current = BuiltinArguments::at_Object(args, index);
        let specifier =
            String_::Get_Isolate_ptr((*state).str_.op_arrow().op_arrow(), (*state).off.wrapping_add(1) as u32, isolate);
        if specifier == b'd' as u16 || specifier == b'f' as u16 || specifier == b'i' as u16 {
            if IsSymbol(current.op_deref()) {
                current = Handle_Object::new_HeapNumber(FactoryBase_Factory::nan_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                ));
            } else {
                let mut params: [DirectHandle_Object; 2] = [
                    DirectHandle_Object::new_Object(current),
                    DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        10,
                    )),
                ];
                let builtin: Handle_JSFunction = if specifier == b'f' as u16 {
                    Isolate::global_parse_float_fun(isolate)
                } else {
                    Isolate::global_parse_int_fun(isolate)
                };
                if !Execution::CallBuiltin(
                    isolate,
                    DirectHandle_JSFunction::new_JSFunction(builtin),
                    DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory
                    )),
                    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b(
                        &raw mut params,
                    )
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                )
                .ToHandle_Object(&raw mut current)
                {
                    return false;
                }
            }
        } else if specifier == b's' as u16 {
            let mut params: [DirectHandle_Object; 1] = [DirectHandle_Object::new_Object(current)];
            if !Execution::CallBuiltin(
                isolate,
                DirectHandle_JSFunction::new_JSFunction(Isolate::string_function(isolate)),
                DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut params)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            )
            .ToHandle_Object(&raw mut current)
            {
                return false;
            }
            // Recurse into string results from type conversions, as they
            // can themselves contain formatting specifiers.
            __Cr_stack_State_3e492::push(
                &raw mut states,
                &mut Formatter_State {
                    str_: Cast_String__Object_Handle(current, SourceLocation::CurrentIfDebug()),
                    off: 0,
                },
            );
        } else if specifier == b'c' as u16
            || specifier == b'o' as u16
            || specifier == b'O' as u16
            || specifier == b'_' as u16
        {
            // We leave the interpretation of %c (CSS), %o (optimally useful
            // formatting), and %O (generic JavaScript object formatting) as
            // well as the non-standard %_ (bypass formatter in Chrome) to
            // the debugger front-end, and preserve these specifiers as well
            // as their arguments verbatim.
            index = index.wrapping_add(1);
            (*state).off = (*state).off.wrapping_add(2);
            continue;
        } else if specifier == b'%' as u16 {
            // Chrome also supports %% as a way to generate a single % in the
            // output.
            (*state).off = (*state).off.wrapping_add(2);
            continue;
        } else {
            (*state).off = (*state).off.wrapping_add(1);
            continue;
        }
        // Replace the |specifier| (including the '%' character) in |target|
        // with the |current| value. We perform the replacement only morally
        // by updating the argument to the conversion result, but leave it to
        // the debugger front-end to perform the actual substitution.
        BuiltinArguments::set_at(args, index, current.op_deref());
        index = index.wrapping_add(1);
        (*state).off = (*state).off.wrapping_add(2);
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Formatter_State {
    pub str_: Handle_String_,
    pub off: i32,
}

// The closures installed on objects returned from `console.context()`
// get a special builtin context with 2 slots, to hold the unique ID of
// the console context and its name.
pub type Enum = u32;
pub const CONSOLE_CONTEXT_ID_INDEX: Enum = Context::MIN_CONTEXT_SLOTS;
pub const CONSOLE_CONTEXT_NAME_INDEX: Enum = 3;
pub const CONSOLE_CONTEXT_SLOTS: Enum = 4;

pub unsafe fn ConsoleCall(isolate: *mut Isolate, args: *const BuiltinArguments, func: rt::MemberFn) {
    if Isolate::is_execution_terminating(isolate) {
        return;
    }
    rt::check!(!Isolate::has_exception(isolate), V8_Fatal, c"!isolate->has_exception()");
    if Isolate::console_delegate(isolate).is_null() {
        return;
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut context_id: i32 = 0;
    let mut context_name = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::anonymous_string(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
    ));
    if !IsNativeContext_Tagged_HeapObject(
        JSFunction::context(BuiltinArguments::target(args).op_arrow().op_arrow()).base,
    ) {
        let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
            JSFunction::context(BuiltinArguments::target(args).op_arrow().op_arrow()),
            isolate,
        );
        let _cmp = CmpEQImpl_Enum_i32(CONSOLE_CONTEXT_SLOTS, Context::length(context.op_arrow().op_arrow().op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"CONSOLE_CONTEXT_SLOTS == context->length()");
        context_id = Cast_Smi_Object_Tagged(
            Context::GetNoCell(context.op_arrow().op_arrow().op_arrow(), CONSOLE_CONTEXT_ID_INDEX as i32),
            SourceLocation::CurrentIfDebug(),
        )
        .value();
        context_name = direct_handle_String_(
            Cast_String__Object_Tagged(
                Context::GetNoCell(context.op_arrow().op_arrow().op_arrow(), CONSOLE_CONTEXT_NAME_INDEX as i32),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
    }
    {
        let mut t_2 = rt::room!(ConsoleCallArguments);
        let this_1 = Isolate::console_delegate(isolate);
        func.get::<unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext), _>(this_1)(
            func.adjust(this_1),
            {
                ConsoleCallArguments::ctor_Isolate_ptr(&raw mut t_2, isolate, args);
                &raw mut t_2
            },
            &ConsoleContext::new_i32(context_id, Utils::ToLocal_DirectHandle_String_(context_name)),
        );
    }
    if Debug::IsRestartFrameScheduled(Isolate::debug(isolate)) {
        Isolate::TerminateExecution(isolate);
    }
}

pub unsafe fn LogTimerEvent(isolate: *mut Isolate, args: BuiltinArguments, se: LogEventStatus) {
    if !(*v8_flags.p()).log_timer_events.to_bool() {
        return;
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut name = unique_ptr_i8_array::new_default_delete_i8_array_0();
    let _name = rt::guard(&raw mut name);
    let mut raw_name: *const i8 = c"default".as_ptr();
    if args.length() > 1 && IsString(BuiltinArguments::op_index(&raw const args, 1)) {
        // Try converting the first argument to a string.
        unique_ptr_i8_array::op_assign_unique_ptr_i8_array_ref(
            &raw mut name,
            &mut rt::scoped(String_::ToCString(
                BuiltinArguments::at_String_(&raw const args, 1).op_arrow().op_arrow(),
                std::ptr::null_mut::<usize>(),
            ))
            .0,
        );
        raw_name = name.get();
    }
    if (*v8_flags.p()).log.to_bool() {
        V8FileLogger::TimerEvent(Isolate::v8_file_logger(isolate), se, raw_name);
    }
}

impl CppBuiltin {
    pub unsafe fn ConsoleClear(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleClear(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleCount(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleCount(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleCountReset(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleCountReset(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleDir(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleDir(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleDirXml(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleDirXml(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleGroupEnd(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleGroupEnd(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleProfile(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleProfile(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleProfileEnd(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleProfileEnd(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleTable(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleTable(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ConsoleClear(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::Clear_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_ConsoleCount(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::Count_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_ConsoleCountReset(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::CountReset_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_ConsoleDir(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::Dir_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_ConsoleDirXml(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::DirXml_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_ConsoleGroupEnd(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::GroupEnd_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_ConsoleProfile(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::Profile_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_ConsoleProfileEnd(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::ProfileEnd_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_ConsoleTable(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::Table_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ConsoleDebug(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleDebug(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleError(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleGroup(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleGroup(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleGroupCollapsed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleGroupCollapsed(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleInfo(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleInfo(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleLog(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleLog(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleTrace(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleTrace(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleWarn(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleWarn(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ConsoleDebug(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    if !Formatter(isolate, &raw mut args, 1) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::Debug_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_ConsoleError(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    if !Formatter(isolate, &raw mut args, 1) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::Error_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_ConsoleGroup(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    if !Formatter(isolate, &raw mut args, 1) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::Group_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_ConsoleGroupCollapsed(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    if !Formatter(isolate, &raw mut args, 1) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::GroupCollapsed_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_ConsoleInfo(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    if !Formatter(isolate, &raw mut args, 1) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::Info_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_ConsoleLog(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    if !Formatter(isolate, &raw mut args, 1) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::Log_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_ConsoleTrace(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    if !Formatter(isolate, &raw mut args, 1) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::Trace_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_ConsoleWarn(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    if !Formatter(isolate, &raw mut args, 1) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::Warn_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ConsoleAssert(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleAssert(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ConsoleAssert(mut args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    if !Formatter(isolate, &raw mut args, 2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::Assert_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ConsoleTime(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleTime(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ConsoleTime(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    LogTimerEvent(isolate, args, kStart);
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::Time_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ConsoleTimeEnd(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleTimeEnd(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ConsoleTimeEnd(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    LogTimerEvent(isolate, args, kEnd);
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::TimeEnd_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ConsoleTimeLog(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleTimeLog(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ConsoleTimeLog(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    LogTimerEvent(isolate, args, kLog);
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::TimeLog_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ConsoleTimeStamp(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleTimeStamp(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ConsoleTimeStamp(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    ConsoleCall(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::TimeStamp_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn InstallContextFunction(
    isolate: *mut Isolate,
    target: DirectHandle_JSObject,
    name: *const i8,
    builtin: Builtin,
    context: DirectHandle_Context,
) {
    let factory = Isolate::factory(isolate);
    let map = DirectHandle_Map::new_Map(Isolate::function_without_prototype_map(isolate));
    let name_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view::__Cr_new_i8_ptr_1bb49(name),
    ));
    let info = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(Factory::NewSharedFunctionInfoForBuiltin(
        factory,
        MaybeDirectHandle_String_::new_String__DirectHandle_String_(name_string),
        builtin,
        1,
        kDontAdapt,
        function_kind::kNormalFunction,
    ));
    SharedFunctionInfo::set_language_mode(info.op_arrow().op_arrow().op_arrow(), language_mode::kSloppy);
    SharedFunctionInfo::set_native(info.op_arrow().op_arrow().op_arrow(), true);
    let fun: DirectHandle_JSFunction = {
        let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(&raw mut t_1, isolate, info, context);
        DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_map(
            &raw mut t_1,
            map,
        )))
    };
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        target,
        DirectHandle_Name::new_String__DirectHandle_String_(name_string),
        DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(fun),
        NONE,
    );
}

impl CppBuiltin {
    pub unsafe fn ConsoleContext(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_ConsoleContext(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_ConsoleContext(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let factory = Isolate::factory(isolate);
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kConsoleContext);
    // Generate a unique ID for the new `console.context`
    // and convert the parameter to a string (defaults to
    // 'anonymous' if unspecified).
    let mut context_name = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::anonymous_string(
        factory as *mut FactoryBase_Factory,
    ));
    if args.length() > 1 {
        let isolate__ = isolate;
        if !Object::ToString_Object_Handle(isolate, BuiltinArguments::at_Object(&raw const args, 1))
            .To_String__DirectHandle_String__ptr(&raw mut context_name)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
    }
    let context_id: i32 = Isolate::last_console_context_id(isolate).wrapping_add(1);
    Isolate::set_last_console_context_id(isolate, context_id);
    let info = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(Factory::NewSharedFunctionInfoForBuiltin(
        factory,
        MaybeDirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"Context".as_ptr(), __size_: 7 },
        )),
        builtin::Illegal,
        0,
        kDontAdapt,
        function_kind::kNormalFunction,
    ));
    SharedFunctionInfo::set_language_mode(info.op_arrow().op_arrow().op_arrow(), language_mode::kSloppy);
    let cons: DirectHandle_JSFunction = {
        let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(
            &raw mut t_1,
            isolate,
            info,
            DirectHandle_Context::new_NativeContext(Isolate::native_context(isolate)),
        );
        DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(&raw mut t_1))
    };
    let prototype = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
        factory,
        DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    JSFunction::SetPrototype(isolate, cons, DirectHandle_Object::new_JSObject_DirectHandle_JSObject(prototype));
    let console_context = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
        factory,
        cons,
        allocation_type::kOld,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let context = Factory::NewBuiltinContext(
        factory,
        DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
        CONSOLE_CONTEXT_SLOTS as i32,
    );
    Context::SetNoCell(
        context.op_arrow().op_arrow().op_arrow(),
        CONSOLE_CONTEXT_ID_INDEX as i32,
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(context_id).base),
        UPDATE_WRITE_BARRIER,
    );
    Context::SetNoCell(
        context.op_arrow().op_arrow().op_arrow(),
        CONSOLE_CONTEXT_NAME_INDEX as i32,
        Tagged_Object::new_TaggedImpl_1_usize(context_name.op_deref().base.base),
        UPDATE_WRITE_BARRIER,
    );
    InstallContextFunction(isolate, console_context, c"dir".as_ptr(), builtin::ConsoleDir, context);
    InstallContextFunction(isolate, console_context, c"dirxml".as_ptr(), builtin::ConsoleDirXml, context);
    InstallContextFunction(isolate, console_context, c"table".as_ptr(), builtin::ConsoleTable, context);
    InstallContextFunction(isolate, console_context, c"groupEnd".as_ptr(), builtin::ConsoleGroupEnd, context);
    InstallContextFunction(isolate, console_context, c"clear".as_ptr(), builtin::ConsoleClear, context);
    InstallContextFunction(isolate, console_context, c"count".as_ptr(), builtin::ConsoleCount, context);
    InstallContextFunction(isolate, console_context, c"countReset".as_ptr(), builtin::ConsoleCountReset, context);
    InstallContextFunction(isolate, console_context, c"profile".as_ptr(), builtin::ConsoleProfile, context);
    InstallContextFunction(isolate, console_context, c"profileEnd".as_ptr(), builtin::ConsoleProfileEnd, context);
    InstallContextFunction(isolate, console_context, c"debug".as_ptr(), builtin::ConsoleDebug, context);
    InstallContextFunction(isolate, console_context, c"error".as_ptr(), builtin::ConsoleError, context);
    InstallContextFunction(isolate, console_context, c"info".as_ptr(), builtin::ConsoleInfo, context);
    InstallContextFunction(isolate, console_context, c"log".as_ptr(), builtin::ConsoleLog, context);
    InstallContextFunction(isolate, console_context, c"warn".as_ptr(), builtin::ConsoleWarn, context);
    InstallContextFunction(isolate, console_context, c"trace".as_ptr(), builtin::ConsoleTrace, context);
    InstallContextFunction(isolate, console_context, c"group".as_ptr(), builtin::ConsoleGroup, context);
    InstallContextFunction(
        isolate,
        console_context,
        c"groupCollapsed".as_ptr(),
        builtin::ConsoleGroupCollapsed,
        context,
    );
    InstallContextFunction(isolate, console_context, c"time".as_ptr(), builtin::ConsoleTime, context);
    InstallContextFunction(isolate, console_context, c"timeLog".as_ptr(), builtin::ConsoleTimeLog, context);
    InstallContextFunction(isolate, console_context, c"timeEnd".as_ptr(), builtin::ConsoleTimeEnd, context);
    InstallContextFunction(isolate, console_context, c"timeStamp".as_ptr(), builtin::ConsoleTimeStamp, context);
    InstallContextFunction(isolate, console_context, c"assert".as_ptr(), builtin::FastConsoleAssert, context);
    Tagged_Object::new_TaggedImpl_1_usize(console_context.op_deref().base.base)
}
