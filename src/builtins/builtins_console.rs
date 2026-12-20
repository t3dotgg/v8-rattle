// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-console.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_callbacks::{LogEventStatus, kEnd, kLog, kStart};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::stack::stack_State;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_VectorOf_T_256_260ef;
use crate::src::builtins::builtins::{Builtin, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{allocation_type, kDontAdapt, language_mode, new_js_object_type};
use crate::src::copies::base::logging::CmpEQImpl_Enum_i32;
use crate::src::debug::debug::Debug;
use crate::src::debug::interface_types::{ConsoleCallArguments, ConsoleContext, ConsoleDelegate};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::{
    Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::function_kind::function_kind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{IsNativeContext_Tagged_HeapObject, IsString, IsSymbol};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_details::NONE;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::roots::roots::ReadOnlyRoots;

/// 2.2 Formatter(args) [https://console.spec.whatwg.org/#formatter]
///
/// This implements the formatter operation defined in the Console
/// specification to the degree that it makes sense for V8.  That
/// means we primarily deal with %s, %i, %f, and %d, and any side
/// effects caused by the type conversions, and we preserve the %o,
/// %c, and %O specifiers and their parameters unchanged, and instead
/// leave it to the debugger front-end to make sense of those.
///
/// Chrome also supports the non-standard bypass format specifier %_
/// which just skips over the parameter.
///
/// This implementation updates the |args| in-place with the results
/// from the conversion.
///
/// The |index| describes the position of the format string within,
/// |args| (starting with 1, since |args| also includes the receiver),
/// which is different for example in case of `console.log` where it
/// is 1 compared to `console.assert` where it is 2.
pub unsafe fn Formatter(isolate: *mut Isolate, args: *mut BuiltinArguments, mut index: i32) -> bool {
    if (*args).length() < index.wrapping_add(2) || !IsString((*args).op_index(index)) {
        return true;
    }
    let mut states = stack_State::new();
    let _states = rt::guard(&raw mut states);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let percent = FactoryBase::<Factory>::internal_percent_sign_string_3164e(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>
    );
    stack_State::__Cr_push_T_13e19::<32>(
        &raw mut states,
        &mut Formatter_State { str_: (*args).at::<String_>(index), off: 0 },
    );
    index = index.wrapping_add(1);
    while !stack_State::__Cr_empty_const_a3607(&raw const states) && index < (*args).length() {
        let state = stack_State::__Cr_top_f4e57::<32>(&raw mut states);
        (*state).off = String_::IndexOf(
            isolate,
            DirectHandle::<String_>::internal_new_T_674_f08ef((*state).str_),
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(percent),
            (*state).off as u32,
        );
        if (*state).off < 0
            || (*state).off
                == (String_::length((*state).str_.internal_op_arrow_const_e867b().op_arrow()) as i32).wrapping_sub(1)
        {
            stack_State::__Cr_pop_60571::<32>(&raw mut states);
            continue;
        }
        let mut current = (*args).at::<Object>(index);
        let specifier = String_::Get_Isolate_ptr(
            (*state).str_.internal_op_arrow_const_e867b().op_arrow(),
            (*state).off.wrapping_add(1) as u32,
            isolate,
        );
        if specifier == b'd' as u16 || specifier == b'f' as u16 || specifier == b'i' as u16 {
            if IsSymbol(current.internal_op_deref_const_2e33d()) {
                current = Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::internal_nan_value_cf2f3(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ));
            } else {
                let mut params: [DirectHandle<Object>; 2] = [
                    DirectHandle::<Object>::internal_new_T_674_f08ef(current),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            10,
                        ),
                    ),
                ];
                let builtin: Handle<JSFunction> = if specifier == b'f' as u16 {
                    Isolate::global_parse_float_fun(isolate)
                } else {
                    Isolate::global_parse_int_fun(isolate)
                };
                if !Execution::CallBuiltin(
                    isolate,
                    DirectHandle::<JSFunction>::internal_new_T_674_f08ef(builtin),
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                        FactoryBase::<Factory>::internal_undefined_value_cd139(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                    base_VectorOf_T_256_260ef::<DirectHandle<Object>, 2>(&raw mut params)
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                )
                .internal_ToHandle_T_const_64_1503d(&raw mut current)
                {
                    return false;
                }
            }
        } else if specifier == b's' as u16 {
            let mut params: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::internal_new_T_674_f08ef(current)];
            if !Execution::CallBuiltin(
                isolate,
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::string_function(isolate)),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut params)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            )
            .internal_ToHandle_T_const_64_1503d(&raw mut current)
            {
                return false;
            }
            // Recurse into string results from type conversions, as they
            // can themselves contain formatting specifiers.
            stack_State::__Cr_push_T_13e19::<32>(
                &raw mut states,
                &mut Formatter_State {
                    str_: internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(
                        current,
                        SourceLocation::CurrentIfDebug(),
                    ),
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
        BuiltinArguments::set_at(args, index, current.internal_op_deref_const_2e33d());
        index = index.wrapping_add(1);
        (*state).off = (*state).off.wrapping_add(2);
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Formatter_State {
    pub str_: Handle<String_>,
    pub off: i32,
}

/// The closures installed on objects returned from `console.context()`
/// get a special builtin context with 2 slots, to hold the unique ID of
/// the console context and its name.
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
    let mut context_name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
        FactoryBase::<Factory>::internal_anonymous_string_3dda5(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    if !IsNativeContext_Tagged_HeapObject(
        JSFunction::context((*args).target().internal_op_arrow_const_e867b().op_arrow()).base,
    ) {
        let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::context((*args).target().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let _cmp = CmpEQImpl_Enum_i32(
            CONSOLE_CONTEXT_SLOTS,
            Context::length(context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"CONSOLE_CONTEXT_SLOTS == context->length()");
        context_id = Cast_Smi_Object_Tagged(
            Context::GetNoCell(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                CONSOLE_CONTEXT_ID_INDEX as i32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .value();
        context_name = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                Context::GetNoCell(
                    context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    CONSOLE_CONTEXT_NAME_INDEX as i32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
    }
    {
        rt::local!(t_2, ConsoleCallArguments);
        let this_1 = Isolate::console_delegate(isolate);
        func.get::<unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext), _>(this_1)(
            func.adjust(this_1),
            {
                ConsoleCallArguments::ctor_Isolate_ptr(t_2, isolate, args);
                t_2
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
    let mut name = unique_ptr_i8_array::__Cr_new_435_2f58f();
    let _name = rt::guard(&raw mut name);
    let mut raw_name: *const i8 = c"default".as_ptr();
    if args.length() > 1 && IsString(args.op_index(1)) {
        // Try converting the first argument to a string.
        unique_ptr_i8_array::__Cr_op_assign_T_2ad63(
            &raw mut name,
            &mut rt::scoped(String_::ToCString(
                args.at::<String_>(1).internal_op_arrow_const_e867b().op_arrow(),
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn InstallContextFunction(
    isolate: *mut Isolate,
    target: DirectHandle<JSObject>,
    name: *const i8,
    builtin: Builtin,
    context: DirectHandle<Context>,
) {
    let factory = Isolate::factory(isolate);
    let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::function_without_prototype_map(isolate));
    let name_string = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
    ));
    let info = DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(Factory::NewSharedFunctionInfoForBuiltin(
        factory,
        MaybeDirectHandle::<String_>::new_T_259::<String_>(name_string),
        builtin,
        1,
        kDontAdapt,
        function_kind::kNormalFunction,
    ));
    SharedFunctionInfo::set_language_mode(
        info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        language_mode::kSloppy,
    );
    SharedFunctionInfo::set_native(info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
    let fun: DirectHandle<JSFunction> = {
        rt::local!(t_1, Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(t_1, isolate, info, context);
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(
            Factory_JSFunctionBuilder::set_map(t_1, map),
        ))
    };
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        target,
        DirectHandle::<Name>::new_T_669::<String_>(name_string),
        DirectHandle::<Object>::new_T_669::<JSFunction>(fun),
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
    let mut context_name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
        FactoryBase::<Factory>::internal_anonymous_string_3dda5(factory as *mut FactoryBase<Factory>),
    );
    if args.length() > 1 {
        let isolate_2 = isolate;
        if !Object::ToString_Object_Handle(isolate, args.at::<Object>(1))
            .internal_To_T_const_85_50569(&raw mut context_name)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
    }
    let context_id = Isolate::last_console_context_id(isolate).wrapping_add(1);
    Isolate::set_last_console_context_id(isolate, context_id);
    let info = DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(Factory::NewSharedFunctionInfoForBuiltin(
        factory,
        MaybeDirectHandle::<String_>::new_T_263::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Context".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        )),
        builtin::Illegal,
        0,
        kDontAdapt,
        function_kind::kNormalFunction,
    ));
    SharedFunctionInfo::set_language_mode(
        info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        language_mode::kSloppy,
    );
    let cons: DirectHandle<JSFunction> = {
        rt::local!(t_1, Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(
            t_1,
            isolate,
            info,
            DirectHandle::<Context>::internal_new_T_674_84c5b::<NativeContext>(Isolate::native_context(isolate)),
        );
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(t_1))
    };
    let prototype = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
        factory,
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    JSFunction::SetPrototype(isolate, cons, DirectHandle::<Object>::new_T_669::<JSObject>(prototype));
    let console_context = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
        factory,
        cons,
        allocation_type::kOld,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let context = Factory::NewBuiltinContext(
        factory,
        DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
        CONSOLE_CONTEXT_SLOTS as i32,
    );
    Context::SetNoCell(
        context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        CONSOLE_CONTEXT_ID_INDEX as i32,
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(context_id).base),
        UPDATE_WRITE_BARRIER,
    );
    Context::SetNoCell(
        context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        CONSOLE_CONTEXT_NAME_INDEX as i32,
        Tagged_Object::new_TaggedImpl_1_usize(context_name.internal_op_deref_const_6bcd5().base.base),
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
    Tagged_Object::new_TaggedImpl_1_usize(console_context.internal_op_deref_const_6bcd5().base.base)
}
