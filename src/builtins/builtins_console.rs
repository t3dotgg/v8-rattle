// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-console.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_callbacks::LogEventStatus;
use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::memory::UniquePtrI8Array;
use crate::lib::stack::StackFormatterState;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::vector::vector_of_array_ref;
use crate::src::builtins::builtins::{Builtin, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{AllocationType, DONT_ADAPT, LanguageMode, NewJSObjectType};
use crate::src::copies::base::logging::cmp_eq_impl_enum;
use crate::src::debug::debug::Debug;
use crate::src::debug::interface_types::{ConsoleCallArguments, ConsoleContext, ConsoleDelegate};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, assign_return_failure_on_exception_2, return_failure_if_exception};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{is_native_context_heap_object, is_string, is_symbol};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::property_details::NONE;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::roots::roots::ReadOnlyRoots;

/// 2.2 formatter(args) [https://console.spec.whatwg.org/#formatter]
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
pub unsafe fn formatter(isolate: *mut Isolate, args: *mut BuiltinArguments, mut index: i32) -> bool {
    if (*args).length() < index.wrapping_add(2) || !is_string((*args).index(index)) {
        return true;
    }
    rt::scoped!(StackFormatterState, states = StackFormatterState::new());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let percent = FactoryBase::<Factory>::percent_sign_string_2::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>
    );
    StackFormatterState::push_move_move::<32>(
        &raw mut states,
        &mut FormatterState { str_: (*args).at::<String>(index), off: 0 },
    );
    index = index.wrapping_add(1);
    while !StackFormatterState::empty(&raw const states) && index < (*args).length() {
        let state = StackFormatterState::top::<32>(&raw mut states);
        (*state).off = String::index_of_string(
            isolate,
            DirectHandle::<String>::from_handle((*state).str_),
            DirectHandle::<String>::from_handle_internalized_string(percent),
            (*state).off as u32,
        );
        if (*state).off < 0 || (*state).off == (String::length((*state).str_.arrow().arrow()) as i32).wrapping_sub(1) {
            StackFormatterState::pop_2::<32>(&raw mut states);
            continue;
        }
        let mut current = (*args).at::<Object>(index);
        let specifier =
            String::get_with_isolate((*state).str_.arrow().arrow(), (*state).off.wrapping_add(1) as u32, isolate);
        if specifier == b'd' as u16 || specifier == b'f' as u16 || specifier == b'i' as u16 {
            if is_symbol(current.deref_object()) {
                current = Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::nan_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ));
            } else {
                let mut params: [DirectHandle<Object>; 2] = [
                    DirectHandle::<Object>::from_handle(current),
                    DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        10,
                    )),
                ];
                let builtin: Handle<JSFunction> = if specifier == b'f' as u16 {
                    Isolate::global_parse_float_fun(isolate)
                } else {
                    Isolate::global_parse_int_fun(isolate)
                };
                if !Execution::call_builtin(
                    isolate,
                    DirectHandle::<JSFunction>::from_handle(builtin),
                    DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    )),
                    vector_of_array_ref::<DirectHandle<Object>, 2>(&raw mut params).to_object_direct_handle_vector(),
                )
                .to_handle(&raw mut current)
                {
                    return false;
                }
            }
        } else if specifier == b's' as u16 {
            let mut params: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle(current)];
            if !Execution::call_builtin(
                isolate,
                DirectHandle::<JSFunction>::from_handle(Isolate::string_function(isolate)),
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut params).to_object_direct_handle_vector(),
            )
            .to_handle(&raw mut current)
            {
                return false;
            }
            // Recurse into string results from type conversions, as they
            // can themselves contain formatting specifiers.
            StackFormatterState::push_move_move::<32>(
                &raw mut states,
                &mut FormatterState { str_: cast::<Handle<Object>, Handle<String>, String, Object>(current), off: 0 },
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
            index += 1;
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
        BuiltinArguments::set_at(args, index, current.deref_object());
        index = index.wrapping_add(1);
        (*state).off = (*state).off.wrapping_add(2);
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterState {
    pub str_: Handle<String>,
    pub off: i32,
}

/// The closures installed on objects returned from `console.context()`
/// get a special builtin context with 2 slots, to hold the unique ID of
/// the console context and its name.
pub type Enum = u32;
pub const CONSOLE_CONTEXT_ID_INDEX: Enum = ContextField::MIN_CONTEXT_SLOTS as u32;
pub const CONSOLE_CONTEXT_NAME_INDEX: Enum = CONSOLE_CONTEXT_ID_INDEX + 1;
pub const CONSOLE_CONTEXT_SLOTS: Enum = CONSOLE_CONTEXT_NAME_INDEX + 1;

pub unsafe fn console_call(isolate: *mut Isolate, args: *const BuiltinArguments, func: rt::MemberFn) {
    if Isolate::is_execution_terminating(isolate) {
        return;
    }
    check!(!Isolate::has_exception(isolate), c"!isolate->has_exception()");
    if Isolate::console_delegate(isolate).is_null() {
        return;
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut context_id: i32 = 0;
    let mut context_name = DirectHandle::<String>::from_handle_internalized_string(
        FactoryBase::<Factory>::anonymous_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    if !is_native_context_heap_object(JSFunction::context((*args).target().arrow().arrow()).base) {
        let context =
            DirectHandle::<Context>::with_object(JSFunction::context((*args).target().arrow().arrow()), isolate);
        let _cmp = cmp_eq_impl_enum(CONSOLE_CONTEXT_SLOTS, Context::length(context.arrow().arrow().arrow()));
        rt::check!(_cmp, v8_fatal, c"CONSOLE_CONTEXT_SLOTS == context->length()");
        context_id = cast::<TaggedObject, TaggedSmi, Smi, Object>(Context::get_no_cell(
            context.arrow().arrow().arrow(),
            CONSOLE_CONTEXT_ID_INDEX as i32,
        ))
        .value();
        context_name = direct_handle_tagged::<Tagged<String>, String>(
            cast::<TaggedObject, Tagged<String>, String, Object>(Context::get_no_cell(
                context.arrow().arrow().arrow(),
                CONSOLE_CONTEXT_NAME_INDEX as i32,
            )),
            isolate,
        );
    }
    {
        rt::local!(t, ConsoleCallArguments);
        let object = Isolate::console_delegate(isolate);
        func.get::<unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext), _>(object)(
            func.adjust(object),
            {
                ConsoleCallArguments::construct_with_isolate(t, isolate, args);
                t
            },
            &ConsoleContext::with_id(context_id, Utils::to_local_string(context_name)),
        );
    }
    if Debug::is_restart_frame_scheduled(Isolate::debug(isolate)) {
        Isolate::terminate_execution(isolate);
    }
}

pub unsafe fn log_timer_event(isolate: *mut Isolate, args: BuiltinArguments, se: LogEventStatus) {
    if !(*V8_FLAGS.p()).log_timer_events.to_bool() {
        return;
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(UniquePtrI8Array, name = UniquePtrI8Array::new());
    let mut raw_name: *const i8 = c"default".as_ptr();
    if args.length() > 1 && is_string(args.index(1)) {
        // Try converting the first argument to a string.
        UniquePtrI8Array::assign_move(
            &raw mut name,
            &mut rt::scoped(String::to_c_string(args.at::<String>(1).arrow().arrow(), std::ptr::null_mut::<usize>())).0,
        );
        raw_name = name.get();
    }
    if (*V8_FLAGS.p()).log.to_bool() {
        V8FileLogger::timer_event(Isolate::v8_file_logger(isolate), se, raw_name);
    }
}

impl CppBuiltin {
    pub unsafe fn ConsoleClear(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_clear(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleCount(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_count(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleCountReset(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_count_reset(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleDir(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_dir(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleDirXml(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_dir_xml(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleGroupEnd(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_group_end(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleProfile(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_profile(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleProfileEnd(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_profile_end(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleTable(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_table(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_console_clear(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::clear_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_count(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::count_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_count_reset(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::count_reset_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_dir(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::dir_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_dir_xml(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::dir_xml_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_group_end(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::group_end_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_profile(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::profile_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_profile_end(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::profile_end_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_table(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::table_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ConsoleDebug(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_debug(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_error(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleGroup(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_group(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleGroupCollapsed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_group_collapsed(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleInfo(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_info(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleLog(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_log(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleTrace(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_trace(args, isolate).base.ptr()
    }

    pub unsafe fn ConsoleWarn(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_warn(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_console_debug(mut args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    if !formatter(isolate, &raw mut args, 1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::debug_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_error(mut args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    if !formatter(isolate, &raw mut args, 1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::error_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_group(mut args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    if !formatter(isolate, &raw mut args, 1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::group_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_group_collapsed(mut args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    if !formatter(isolate, &raw mut args, 1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::group_collapsed_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_info(mut args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    if !formatter(isolate, &raw mut args, 1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::info_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_log(mut args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    if !formatter(isolate, &raw mut args, 1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::log_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_trace(mut args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    if !formatter(isolate, &raw mut args, 1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::trace_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_warn(mut args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    if !formatter(isolate, &raw mut args, 1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::warn_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ConsoleAssert(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_assert(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_console_assert(mut args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    if !formatter(isolate, &raw mut args, 2) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::assert_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if Isolate::has_exception(isolate) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ConsoleTime(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_time(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_console_time(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    log_timer_event(isolate, args, LogEventStatus::Start);
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::time_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    return_failure_if_exception!(isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ConsoleTimeEnd(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_time_end(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_console_time_end(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    log_timer_event(isolate, args, LogEventStatus::End);
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::time_end_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    return_failure_if_exception!(isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ConsoleTimeLog(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_time_log(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_console_time_log(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    log_timer_event(isolate, args, LogEventStatus::Log);
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::time_log_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    return_failure_if_exception!(isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ConsoleTimeStamp(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_time_stamp(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_console_time_stamp(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    console_call(
        isolate,
        &raw const args,
        rt::MemberFn::new(
            ConsoleDelegate::time_stamp_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    return_failure_if_exception!(isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn install_context_function(
    isolate: *mut Isolate,
    target: DirectHandle<JSObject>,
    name: *const i8,
    builtin: Builtin,
    context: DirectHandle<Context>,
) {
    let factory = Isolate::factory(isolate);
    let map = DirectHandle::<Map>::from_handle(Isolate::function_without_prototype_map(isolate));
    let name_string = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8>::from_s(name),
    ));
    let info = DirectHandle::<SharedFunctionInfo>::from_handle(Factory::new_shared_function_info_for_builtin(
        factory,
        MaybeDirectHandle::<String>::from_direct_handle(name_string),
        builtin,
        1,
        DONT_ADAPT,
        FunctionKind::NormalFunction,
    ));
    SharedFunctionInfo::set_language_mode(info.arrow().arrow().arrow(), LanguageMode::Sloppy);
    SharedFunctionInfo::set_native(info.arrow().arrow().arrow(), true);
    let fun: DirectHandle<JSFunction> = {
        rt::local!(t = JSFunctionBuilder::construct(isolate, info, context));
        DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(JSFunctionBuilder::set_map(t, map)))
    };
    JSObject::add_property(
        isolate,
        target,
        DirectHandle::<Name>::from_direct_handle(name_string),
        DirectHandle::<Object>::from_direct_handle_js_function(fun),
        NONE,
    );
}

impl CppBuiltin {
    pub unsafe fn ConsoleContext(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_context(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_console_context(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let factory = Isolate::factory(isolate);
    Isolate::count_usage(isolate, UseCounterFeature::ConsoleContext);
    // Generate a unique ID for the new `console.context`
    // and convert the parameter to a string (defaults to
    // 'anonymous' if unspecified).
    let mut context_name = DirectHandle::<String>::from_handle_internalized_string(
        FactoryBase::<Factory>::anonymous_string::<Isolate>(factory as *mut FactoryBase<Factory>),
    );
    if args.length() > 1 {
        assign_return_failure_on_exception_2!(
            &raw mut context_name,
            Object::to_string_object_handle(isolate, args.at::<Object>(1)),
            isolate
        );
    }
    let context_id = Isolate::last_console_context_id(isolate).wrapping_add(1);
    Isolate::set_last_console_context_id(isolate, context_id);
    let info = DirectHandle::<SharedFunctionInfo>::from_handle(Factory::new_shared_function_info_for_builtin(
        factory,
        MaybeDirectHandle::<String>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Context".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        )),
        builtin::Illegal,
        0,
        DONT_ADAPT,
        FunctionKind::NormalFunction,
    ));
    SharedFunctionInfo::set_language_mode(info.arrow().arrow().arrow(), LanguageMode::Sloppy);
    let cons: DirectHandle<JSFunction> = {
        rt::local!(
            t = JSFunctionBuilder::construct(
                isolate,
                info,
                DirectHandle::<Context>::from_handle_native_context(Isolate::native_context(isolate))
            )
        );
        DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
    };
    let prototype = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
        factory,
        DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    JSFunction::set_prototype(isolate, cons, DirectHandle::<Object>::from_direct_handle_js_object(prototype));
    let console_context = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
        factory,
        cons,
        AllocationType::Old,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let context = Factory::new_builtin_context(
        factory,
        DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
        CONSOLE_CONTEXT_SLOTS as i32,
    );
    Context::set_no_cell(
        context.arrow().arrow().arrow(),
        CONSOLE_CONTEXT_ID_INDEX as i32,
        TaggedObject::from_tagged_impl(Smi::from_int(context_id).base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    Context::set_no_cell(
        context.arrow().arrow().arrow(),
        CONSOLE_CONTEXT_NAME_INDEX as i32,
        TaggedObject::from_tagged_impl(context_name.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    install_context_function(isolate, console_context, c"dir".as_ptr(), builtin::ConsoleDir, context);
    install_context_function(isolate, console_context, c"dirxml".as_ptr(), builtin::ConsoleDirXml, context);
    install_context_function(isolate, console_context, c"table".as_ptr(), builtin::ConsoleTable, context);
    install_context_function(isolate, console_context, c"groupEnd".as_ptr(), builtin::ConsoleGroupEnd, context);
    install_context_function(isolate, console_context, c"clear".as_ptr(), builtin::ConsoleClear, context);
    install_context_function(isolate, console_context, c"count".as_ptr(), builtin::ConsoleCount, context);
    install_context_function(isolate, console_context, c"countReset".as_ptr(), builtin::ConsoleCountReset, context);
    install_context_function(isolate, console_context, c"profile".as_ptr(), builtin::ConsoleProfile, context);
    install_context_function(isolate, console_context, c"profileEnd".as_ptr(), builtin::ConsoleProfileEnd, context);
    install_context_function(isolate, console_context, c"debug".as_ptr(), builtin::ConsoleDebug, context);
    install_context_function(isolate, console_context, c"error".as_ptr(), builtin::ConsoleError, context);
    install_context_function(isolate, console_context, c"info".as_ptr(), builtin::ConsoleInfo, context);
    install_context_function(isolate, console_context, c"log".as_ptr(), builtin::ConsoleLog, context);
    install_context_function(isolate, console_context, c"warn".as_ptr(), builtin::ConsoleWarn, context);
    install_context_function(isolate, console_context, c"trace".as_ptr(), builtin::ConsoleTrace, context);
    install_context_function(isolate, console_context, c"group".as_ptr(), builtin::ConsoleGroup, context);
    install_context_function(
        isolate,
        console_context,
        c"groupCollapsed".as_ptr(),
        builtin::ConsoleGroupCollapsed,
        context,
    );
    install_context_function(isolate, console_context, c"time".as_ptr(), builtin::ConsoleTime, context);
    install_context_function(isolate, console_context, c"timeLog".as_ptr(), builtin::ConsoleTimeLog, context);
    install_context_function(isolate, console_context, c"timeEnd".as_ptr(), builtin::ConsoleTimeEnd, context);
    install_context_function(isolate, console_context, c"timeStamp".as_ptr(), builtin::ConsoleTimeStamp, context);
    install_context_function(isolate, console_context, c"assert".as_ptr(), builtin::FastConsoleAssert, context);
    TaggedObject::from_tagged_impl(console_context.deref().base.base)
}
