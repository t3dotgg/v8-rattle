// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-internal.cc

use crate::src::base::logging::fatal;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, throw_new_error_return_failure_2};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::factory::Factory;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;

impl CppBuiltin {
    pub unsafe fn Illegal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_illegal(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_illegal(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    // Make it distinguishable from other UNREACHABLE() calls for convenience.
    fatal!(c"Called Illegal builtin")
}

impl CppBuiltin {
    pub unsafe fn IllegalInvocationThrower(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_illegal_invocation_thrower(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_illegal_invocation_thrower(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    return Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IllegalInvocation).deref().base.base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

impl CppBuiltin {
    pub unsafe fn EmptyFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_empty_function(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_empty_function(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

impl CppBuiltin {
    /// TODO(366374966): remove this second version of EmptyFunction once the
    /// CPP macro becomes the source of truth for the builtin's formal parameter
    /// count.
    pub unsafe fn EmptyFunction1(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // TODO(366374966): remove this second version of EmptyFunction once the
        // CPP macro becomes the source of truth for the builtin's formal parameter
        // count.
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_empty_function1(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_empty_function1(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn builtin_impl_unsupported_thrower(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    return Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_error(Isolate::factory(isolate), MessageTemplate::Unsupported).deref().base.base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

impl CppBuiltin {
    pub unsafe fn UnsupportedThrower(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_unsupported_thrower(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_strict_poison_pill_thrower(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    throw_new_error_return_failure_2!(isolate);
}

impl CppBuiltin {
    pub unsafe fn StrictPoisonPillThrower(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_strict_poison_pill_thrower(args, isolate).base.ptr()
    }
}
