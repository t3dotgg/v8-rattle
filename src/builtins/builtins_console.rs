// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-console.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_callbacks::LogEventStatus;
use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::deque::deque;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::lib::stack::stack;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq_3};
use crate::src::base::vector::vector_of_2;
use crate::src::builtins::builtins::{Builtin, CppBuiltin};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{AllocationType, DONT_ADAPT, LanguageMode, NewJSObjectType};
use crate::src::debug::interface_types::{ConsoleCallArguments, ConsoleContext, ConsoleDelegate};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, assign_return_failure_on_exception_2, return_failure_if_exception};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::JSFunctionBuilder;
use crate::src::logging::log::log;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_object::{is_native_context_heap_object, is_string, is_symbol};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::property_details::NONE;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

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
pub unsafe fn formatter(isolate: Ptr<Isolate>, args: Ptr<BuiltinArguments>, mut index: i32) -> bool {
    if args.length() < index.wrapping_add(2) || !is_string(args.index(index)) {
        return true;
    }
    rt::scoped!(stack<FormatterState, deque<FormatterState>>, states = stack::<FormatterState, deque<FormatterState>>::new());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let percent = isolate.factory().percent_sign_string_2();
    states.push_move::<32>(Ptr::to(&mut FormatterState { str_: args.at::<Handle_2<String>>(index), off: 0 }));
    index = index.wrapping_add(1);
    while !states.empty() && index < args.length() {
        let state = states.top_mut::<32>();
        state.m().off = String::index_of_string(
            isolate,
            DirectHandle::from_handle(state.str_),
            DirectHandle::from_handle_internalized_string(percent),
            state.off as u32,
        );
        if state.off < 0 || state.off == (state.str_.length() as i32).wrapping_sub(1) {
            states.pop::<32>();
            continue;
        }
        let mut current = args.at::<Handle<Object>>(index);
        let specifier = state.str_.get_with_isolate(state.off.wrapping_add(1) as u32, isolate);
        if specifier == b'd' as u16 || specifier == b'f' as u16 || specifier == b'i' as u16 {
            if is_symbol(current.deref_object()) {
                current = Handle::<Object>::from_handle(isolate.factory().nan_value());
            } else {
                let mut params: [DirectHandle<Object, Handle<Object>>; 2] = [
                    DirectHandle::<Object, Handle<Object>>::from_handle(current),
                    DirectHandle::<Object, Handle<Object>>::from_handle_number(
                        isolate.factory().new_number_from_int(10),
                    ),
                ];
                let builtin: Handle_2<JSFunction> = if specifier == b'f' as u16 {
                    isolate.global_parse_float_fun()
                } else {
                    isolate.global_parse_int_fun()
                };
                if !Execution::call_builtin(
                    isolate,
                    DirectHandle::from_handle(builtin),
                    DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
                    vector_of_2(params.p()).to_vector(),
                )
                .to_handle_2(current.p())
                {
                    return false;
                }
            }
        } else if specifier == b's' as u16 {
            let mut params: [DirectHandle<Object, Handle<Object>>; 1] =
                [DirectHandle::<Object, Handle<Object>>::from_handle(current)];
            if !Execution::call_builtin(
                isolate,
                DirectHandle::from_handle(isolate.string_function()),
                DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
                vector_of_2(params.p()).to_vector(),
            )
            .to_handle_2(current.p())
            {
                return false;
            }
            // Recurse into string results from type conversions, as they
            // can themselves contain formatting specifiers.
            states
                .push_move::<32>(Ptr::to(&mut FormatterState { str_: cast::<String, Object, _, _>(current), off: 0 }));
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
            state.m().off = state.off.wrapping_add(2);
            continue;
        } else if specifier == b'%' as u16 {
            // Chrome also supports %% as a way to generate a single % in the
            // output.
            state.m().off = state.off.wrapping_add(2);
            continue;
        } else {
            state.m().off = state.off.wrapping_add(1);
            continue;
        }
        // Replace the |specifier| (including the '%' character) in |target|
        // with the |current| value. We perform the replacement only morally
        // by updating the argument to the conversion result, but leave it to
        // the debugger front-end to perform the actual substitution.
        args.set_at(index, current.deref_object());
        index = index.wrapping_add(1);
        state.m().off = state.off.wrapping_add(2);
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterState {
    pub str_: Handle_2<String>,
    pub off: i32,
}

/// The closures installed on objects returned from `console.context()`
/// get a special builtin context with 2 slots, to hold the unique ID of
/// the console context and its name.
pub type Enum = u32;
pub const CONSOLE_CONTEXT_ID_INDEX: Enum = ContextField::MIN_CONTEXT_SLOTS as u32;
pub const CONSOLE_CONTEXT_NAME_INDEX: Enum = CONSOLE_CONTEXT_ID_INDEX + 1;
pub const CONSOLE_CONTEXT_SLOTS: Enum = CONSOLE_CONTEXT_NAME_INDEX + 1;

pub unsafe fn console_call(isolate: Ptr<Isolate>, args: Ptr<BuiltinArguments>, func: rt::MemberFn) {
    if isolate.is_execution_terminating() {
        return;
    }
    check!(!isolate.has_exception(), c"!isolate->has_exception()");
    if isolate.console_delegate().is_null() {
        return;
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut context_id: i32 = 0;
    let mut context_name =
        <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().anonymous_string());
    if !is_native_context_heap_object(args.target().context().base) {
        let context = <DirectHandle<Context>>::with_object(args.target().context(), isolate);
        check_eq_3!(CONSOLE_CONTEXT_SLOTS, context.length(), c"CONSOLE_CONTEXT_SLOTS == context->length()");
        context_id = cast::<Smi, Object, _, TaggedSmi>(context.get_no_cell(CONSOLE_CONTEXT_ID_INDEX as i32)).value();
        context_name = direct_handle_tagged::<String, _, Handle_2<String>>(
            cast::<String, Object, _, Tagged<String>>(context.get_no_cell(CONSOLE_CONTEXT_NAME_INDEX as i32)),
            isolate,
        );
    }
    {
        rt::local!(t, ConsoleCallArguments);
        let object = isolate.console_delegate();
        func.get::<unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext), _>(object)(
            func.adjust(object).raw(),
            ({
                t.construct_with_isolate(isolate, args);
                t
            })
            .raw(),
            Ptr::to(&mut ConsoleContext::with_id(context_id, Utils::to_local_string(context_name))).raw(),
        );
    }
    if isolate.debug().is_restart_frame_scheduled() {
        isolate.terminate_execution();
    }
}

pub unsafe fn log_timer_event(isolate: Ptr<Isolate>, args: BuiltinArguments, se: LogEventStatus) {
    if !V8_FLAGS.log_timer_events.to_value() {
        return;
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
        name = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
    );
    let mut raw_name = c"default".p();
    if args.length() > 1 && is_string(args.index(1)) {
        // Try converting the first argument to a string.
        name.assign_move(Ptr::to(&mut rt::scoped(args.at::<Handle_2<String>>(1).to_c_string(Ptr::null())).0));
        raw_name = name.get();
    }
    log!(isolate, timer_event(se, raw_name));
}

impl CppBuiltin {
    pub unsafe fn ConsoleClear(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_clear(args, isolate).ptr()
    }

    pub unsafe fn ConsoleCount(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_count(args, isolate).ptr()
    }

    pub unsafe fn ConsoleCountReset(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_count_reset(args, isolate).ptr()
    }

    pub unsafe fn ConsoleDir(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_dir(args, isolate).ptr()
    }

    pub unsafe fn ConsoleDirXml(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_dir_xml(args, isolate).ptr()
    }

    pub unsafe fn ConsoleGroupEnd(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_group_end(args, isolate).ptr()
    }

    pub unsafe fn ConsoleProfile(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_profile(args, isolate).ptr()
    }

    pub unsafe fn ConsoleProfileEnd(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_profile_end(args, isolate).ptr()
    }

    pub unsafe fn ConsoleTable(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_table(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_console_clear(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::clear_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_count(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::count_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_count_reset(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::count_reset_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_dir(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::dir_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_dir_xml(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::dir_xml_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_group_end(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::group_end_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_profile(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::profile_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_profile_end(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::profile_end_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_table(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::table_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ConsoleDebug(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_debug(args, isolate).ptr()
    }

    pub unsafe fn ConsoleError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_error(args, isolate).ptr()
    }

    pub unsafe fn ConsoleGroup(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_group(args, isolate).ptr()
    }

    pub unsafe fn ConsoleGroupCollapsed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_group_collapsed(args, isolate).ptr()
    }

    pub unsafe fn ConsoleInfo(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_info(args, isolate).ptr()
    }

    pub unsafe fn ConsoleLog(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_log(args, isolate).ptr()
    }

    pub unsafe fn ConsoleTrace(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_trace(args, isolate).ptr()
    }

    pub unsafe fn ConsoleWarn(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_warn(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_console_debug(mut args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if !formatter(isolate, args.p(), 1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::debug_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_error(mut args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if !formatter(isolate, args.p(), 1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::error_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_group(mut args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if !formatter(isolate, args.p(), 1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::group_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_group_collapsed(mut args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if !formatter(isolate, args.p(), 1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::group_collapsed_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_info(mut args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if !formatter(isolate, args.p(), 1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::info_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_log(mut args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if !formatter(isolate, args.p(), 1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::log_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_trace(mut args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if !formatter(isolate, args.p(), 1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::trace_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_console_warn(mut args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if !formatter(isolate, args.p(), 1) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::warn_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ConsoleAssert(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_assert(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_console_assert(mut args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    if !formatter(isolate, args.p(), 2) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::assert_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    if isolate.has_exception() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn ConsoleTime(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_time(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_console_time(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    log_timer_event(isolate, args, LogEventStatus::Start);
    console_call(
        isolate,
        args.p(),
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_time_end(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_console_time_end(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    log_timer_event(isolate, args, LogEventStatus::End);
    console_call(
        isolate,
        args.p(),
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_time_log(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_console_time_log(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    log_timer_event(isolate, args, LogEventStatus::Log);
    console_call(
        isolate,
        args.p(),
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
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_time_stamp(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_console_time_stamp(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    console_call(
        isolate,
        args.p(),
        rt::MemberFn::new(
            ConsoleDelegate::time_stamp_by_pointer
                as unsafe fn(*mut ConsoleDelegate, *const ConsoleCallArguments, *const ConsoleContext),
        ),
    );
    return_failure_if_exception!(isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn install_context_function(
    isolate: Ptr<Isolate>,
    target: DirectHandle<JSObject>,
    name: Ptr<i8>,
    builtin: Builtin,
    context: DirectHandle<Context>,
) {
    let factory = isolate.factory();
    let map = <DirectHandle<Map>>::from_handle(isolate.function_without_prototype_map());
    let name_string =
        <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::from_value(name)));
    let info = <DirectHandle<SharedFunctionInfo>>::from_handle(factory.new_shared_function_info_for_builtin(
        MaybeDirectHandle::from_direct_handle(name_string),
        builtin,
        1,
        DONT_ADAPT,
        FunctionKind::NormalFunction,
    ));
    info.set_language_mode(LanguageMode::Sloppy);
    info.set_native(true);
    let fun: DirectHandle<JSFunction> = {
        rt::local!(t = JSFunctionBuilder::construct(isolate, info, context));
        <DirectHandle<JSFunction>>::from_handle(t.set_map(map).build())
    };
    JSObject::add_property(
        isolate,
        target,
        DirectHandle::from_direct_handle(name_string),
        DirectHandle::from_direct_handle_js_function(fun),
        NONE,
    );
}

impl CppBuiltin {
    pub unsafe fn ConsoleContext(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_console_context(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_console_context(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let factory = isolate.factory();
    isolate.count_usage(UseCounterFeature::ConsoleContext);
    // Generate a unique ID for the new `console.context`
    // and convert the parameter to a string (defaults to
    // 'anonymous' if unspecified).
    let mut context_name = <DirectHandle<String>>::from_handle_internalized_string(factory.anonymous_string());
    if args.length() > 1 {
        assign_return_failure_on_exception_2!(
            isolate,
            context_name.p(),
            Object::to_string_object_handle(isolate, args.at::<Handle<Object>>(1))
        );
    }
    let context_id = isolate.last_console_context_id().wrapping_add(1);
    isolate.set_last_console_context_id(context_id);
    let info = <DirectHandle<SharedFunctionInfo>>::from_handle(factory.new_shared_function_info_for_builtin(
        MaybeDirectHandle::from_handle::<String, _>(factory.internalize_utf8_string(string_view::of(c"Context"))),
        builtin::Illegal,
        0,
        DONT_ADAPT,
        FunctionKind::NormalFunction,
    ));
    info.set_language_mode(LanguageMode::Sloppy);
    let cons: DirectHandle<JSFunction> = {
        rt::local!(
            t = JSFunctionBuilder::construct(
                isolate,
                info,
                <DirectHandle<Context>>::from_handle_native_context(isolate.native_context())
            )
        );
        <DirectHandle<JSFunction>>::from_handle(t.build())
    };
    let prototype = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
        DirectHandle::from_handle(isolate.object_function()),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    JSFunction::set_prototype(isolate, cons, DirectHandle::from_direct_handle_js_object(prototype));
    let console_context = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
        cons,
        AllocationType::Old,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    // DCHECK(is_js_object(*console_context));
    let context =
        factory.new_builtin_context(DirectHandle::from_handle(isolate.native_context()), CONSOLE_CONTEXT_SLOTS as i32);
    context.set_no_cell(
        CONSOLE_CONTEXT_ID_INDEX as i32,
        TaggedObject::from_tagged_impl(Smi::from_int(context_id).base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    context.set_no_cell(
        CONSOLE_CONTEXT_NAME_INDEX as i32,
        TaggedObject::from_tagged_impl(context_name.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    install_context_function(isolate, console_context, c"dir".p(), builtin::ConsoleDir, context);
    install_context_function(isolate, console_context, c"dirxml".p(), builtin::ConsoleDirXml, context);
    install_context_function(isolate, console_context, c"table".p(), builtin::ConsoleTable, context);
    install_context_function(isolate, console_context, c"groupEnd".p(), builtin::ConsoleGroupEnd, context);
    install_context_function(isolate, console_context, c"clear".p(), builtin::ConsoleClear, context);
    install_context_function(isolate, console_context, c"count".p(), builtin::ConsoleCount, context);
    install_context_function(isolate, console_context, c"countReset".p(), builtin::ConsoleCountReset, context);
    install_context_function(isolate, console_context, c"profile".p(), builtin::ConsoleProfile, context);
    install_context_function(isolate, console_context, c"profileEnd".p(), builtin::ConsoleProfileEnd, context);
    install_context_function(isolate, console_context, c"debug".p(), builtin::ConsoleDebug, context);
    install_context_function(isolate, console_context, c"error".p(), builtin::ConsoleError, context);
    install_context_function(isolate, console_context, c"info".p(), builtin::ConsoleInfo, context);
    install_context_function(isolate, console_context, c"log".p(), builtin::ConsoleLog, context);
    install_context_function(isolate, console_context, c"warn".p(), builtin::ConsoleWarn, context);
    install_context_function(isolate, console_context, c"trace".p(), builtin::ConsoleTrace, context);
    install_context_function(isolate, console_context, c"group".p(), builtin::ConsoleGroup, context);
    install_context_function(isolate, console_context, c"groupCollapsed".p(), builtin::ConsoleGroupCollapsed, context);
    install_context_function(isolate, console_context, c"time".p(), builtin::ConsoleTime, context);
    install_context_function(isolate, console_context, c"timeLog".p(), builtin::ConsoleTimeLog, context);
    install_context_function(isolate, console_context, c"timeEnd".p(), builtin::ConsoleTimeEnd, context);
    install_context_function(isolate, console_context, c"timeStamp".p(), builtin::ConsoleTimeStamp, context);
    install_context_function(isolate, console_context, c"assert".p(), builtin::FastConsoleAssert, context);
    TaggedObject::from_tagged_impl(console_context.deref().base.base)
}
