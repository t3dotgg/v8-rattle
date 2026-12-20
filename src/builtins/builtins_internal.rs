// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-internal.cc

use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::factory::Factory;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

impl CppBuiltin {
    pub unsafe fn Illegal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_Illegal(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_Illegal(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // Make it distinguishable from other UNREACHABLE() calls for convenience.
    rt::fatal!(V8_Fatal, c"Called Illegal builtin")
}

impl CppBuiltin {
    pub unsafe fn IllegalInvocationThrower(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_IllegalInvocationThrower(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_IllegalInvocationThrower(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kIllegalInvocation)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

impl CppBuiltin {
    pub unsafe fn EmptyFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_EmptyFunction(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_EmptyFunction(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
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
        Builtin_Impl_EmptyFunction1(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_EmptyFunction1(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Builtin_Impl_UnsupportedThrower(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewError(Isolate::factory(isolate_2), message_template::kUnsupported)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

impl CppBuiltin {
    pub unsafe fn UnsupportedThrower(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_UnsupportedThrower(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_StrictPoisonPillThrower(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kStrictPoisonPill)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

impl CppBuiltin {
    pub unsafe fn StrictPoisonPillThrower(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_StrictPoisonPillThrower(args, isolate).base.ptr()
    }
}
