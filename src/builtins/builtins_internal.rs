// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-internal.cc

use crate::src::base::logging::fatal;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, throw_new_error_return_failure};
use crate::src::handles::handles::HandleScope;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

impl CppBuiltin {
    pub unsafe fn Illegal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_illegal(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_illegal(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Make it distinguishable from other UNREACHABLE() calls for convenience.
    fatal!(c"Called Illegal builtin")
}

impl CppBuiltin {
    pub unsafe fn IllegalInvocationThrower(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_illegal_invocation_thrower(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_illegal_invocation_thrower(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::IllegalInvocation));
}

impl CppBuiltin {
    pub unsafe fn EmptyFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_empty_function(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_empty_function(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    /// TODO(366374966): remove this second version of EmptyFunction once the
    /// CPP macro becomes the source of truth for the builtin's formal parameter
    /// count.
    pub unsafe fn EmptyFunction1(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // TODO(366374966): remove this second version of EmptyFunction once the
        // CPP macro becomes the source of truth for the builtin's formal parameter
        // count.
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_empty_function1(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_empty_function1(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_unsupported_thrower(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    throw_new_error_return_failure!(isolate, new_error(MessageTemplate::Unsupported));
}

impl CppBuiltin {
    pub unsafe fn UnsupportedThrower(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_unsupported_thrower(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_strict_poison_pill_thrower(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::StrictPoisonPill));
}

impl CppBuiltin {
    pub unsafe fn StrictPoisonPillThrower(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_strict_poison_pill_thrower(args, isolate).ptr()
    }
}
