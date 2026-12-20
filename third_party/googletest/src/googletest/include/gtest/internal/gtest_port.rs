// Copyright 2005, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h

use crate::imports;
use crate::imports::{
    __errno_location, cerr, fclose, fdopen, fflush, fileno, fopen, getenv, isatty, pthread_getspecific,
    pthread_key_create, pthread_key_delete, pthread_mutex_destroy, pthread_mutex_init, pthread_mutex_lock,
    pthread_mutex_unlock, pthread_self, pthread_setspecific, strcasecmp, strerror,
};
use crate::lib::ctype::{isalnum, isalpha, isdigit, islower, isspace, isupper, isxdigit, tolower, toupper};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{UniquePtrValueHolderFactory_3, default_delete, unique_ptr};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::pthread::pthread_equal;
use crate::lib::regex::basic_regex;
use crate::lib::string::basic_string;
use crate::lib::vector::VectorTraceInfo;
use crate::lib::x86_64_linux_gnu::bits::unistd;
use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::{pthread_mutex_t, pthread_mutexattr_t};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Sequence;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultReporterInterface;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParamIteratorInterfaceVtable;
use crate::third_party::googletest::src::googletest::src::gtest::is_true;

/// A simple C++ wrapper for <regex.h> or <regex>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE {
    pub pattern: basic_string<i8>,
    pub is_valid: bool,
    pub regex: basic_regex,
}

impl RE {
    /// Constructs an RE from a string.
    /// NOLINT
    #[inline]
    pub unsafe fn construct(this: *mut Self, regex: *const basic_string<i8>) {
        <basic_string<i8>>::construct(&raw mut (*this).pattern);
        basic_regex::construct(&raw mut (*this).regex);
        Self::init(this, <basic_string<i8>>::c_str(regex));
    }

    /// Returns the string representation of the regex.
    #[inline]
    pub unsafe fn pattern(this: *const Self) -> *const i8 { <basic_string<i8>>::c_str(&raw const (*this).pattern) }

    /// full_match(str, re) returns true if and only if regular expression re
    /// matches the entire str.
    /// partial_match(str, re) returns true if and only if regular expression re
    /// matches a substring of str (including str itself).
    #[inline]
    pub unsafe fn full_match(str_: *const basic_string<i8>, re: *const Self) -> bool {
        Self::full_match_str(<basic_string<i8>>::c_str(str_), re)
    }

    #[inline]
    pub unsafe fn partial_match(str_: *const basic_string<i8>, re: *const Self) -> bool {
        Self::partial_match_str(<basic_string<i8>>::c_str(str_), re)
    }
}

// Defines logging utilities:
//   GTEST_LOG_(severity) - logs messages at the specified severity level. The
//                          message itself is streamed into the macro.
//   LogToStderr()  - directs all log messages to stderr.
//   flush_info_log() - flushes informational log messages.

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GTestLogSeverity {
    GTEST_INFO,
    GTEST_WARNING,
    GTEST_ERROR,
    GTEST_FATAL,
}

/// Formats log entry severity, provides a stream object for streaming the
/// log message, and terminates the message with a newline when going out of
/// scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTestLog {
    pub severity: GTestLogSeverity,
}

impl GTestLog {
    #[inline]
    pub unsafe fn get_stream(this: *mut Self) -> *mut basic_ostream { cerr.p() }
}

impl rt::Destroy for GTestLog {
    #[inline(always)]
    unsafe fn destroy(this: *mut GTestLog) { GTestLog::destroy(this) }
}

#[inline]
pub unsafe fn flush_info_log() { fflush(std::ptr::null_mut::<IOFILE>()); }

// INTERNAL IMPLEMENTATION - DO NOT USE.
//
// GTEST_CHECK_ is an all-mode assert. It aborts the program if the condition
// is not satisfied.
//  Synopsis:
//    GTEST_CHECK_(boolean_condition);
//     or
//    GTEST_CHECK_(boolean_condition) << "Additional message";
//
//    This checks the condition and if the condition is not satisfied
//    it prints message about the condition violation, including the
//    condition itself, plus additional message streamed into it, if any,
//    and then it aborts the program. It aborts the program irrespective of
//    whether it is built in the debug mode or not.
macro_rules! gtest_check_ {
    ($condition:expr) => {
        if !crate::third_party::googletest::src::googletest::src::gtest::is_true($condition) {
            {
                rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::GTestLog);
                crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::GTestLog::construct(t.p(), crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(), 240);
                crate::lib::ostream::print_str(crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::GTestLog::get_stream(t.live()), c"Condition vtable_ != nullptr failed. ".as_ptr());
            }
        }
    };
}
pub(crate) use gtest_check_;

macro_rules! gtest_check__2 {
    ($condition:expr) => {
        if !crate::third_party::googletest::src::googletest::src::gtest::is_true($condition) {
            {
                rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::GTestLog);
                crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::GTestLog::construct(t.p(), crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(), 246);
                crate::lib::ostream::print_str(crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::GTestLog::get_stream(t.live()), c"Condition vtable_ != nullptr failed. ".as_ptr());
            }
        }
    };
}
pub(crate) use gtest_check__2;

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
///
/// Use implicit_cast_ as a safe version of static_cast for upcasting in
/// the type hierarchy (e.g. casting a Foo* to a SuperclassOfFoo* or a
/// const Foo*).  When you use implicit_cast_, the compiler checks that
/// the cast is safe.  Such explicit ImplicitCast_s are necessary in
/// surprisingly many situations where C++ demands an exact type match
/// instead of an argument type convertible to a target type.
///
/// The syntax for using implicit_cast_ is the same as for static_cast:
///
///   implicit_cast_<ToType>(expr)
///
/// implicit_cast_ would have been part of the C++ standard library,
/// but the proposal was submitted too late.  It will probably make
/// its way into the language in the future.
///
/// This relatively ugly name is intentional. It prevents clashes with
/// similar functions users may have (e.g., implicit_cast). The internal
/// namespace alone is not enough because the function can be found by ADL.
#[inline]
pub unsafe fn implicit_cast_<To: Copy>(x: To) -> To { x }

/// Downcasts the pointer of type Base to Derived.
/// Derived must be a subclass of Base. The parameter MUST
/// point to a class of type Derived, not any subclass of it.
/// When RTTI is available, the function performs a runtime
/// check to enforce this.
pub unsafe fn checked_downcast_to_actual_type_const<T: Copy, Derived: Copy>(
    base: *const ParamIteratorInterfaceVtable<T>,
) -> *const Derived {
    base as *const Derived
}

pub unsafe fn checked_downcast_to_actual_type<Base: Copy, Derived: Copy>(base: *mut Base) -> *mut Derived {
    base as *mut Derived
}

/// MutexBase and Mutex implement mutex on pthreads-based platforms.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexBase {
    // A static mutex may be used before main() is entered.  It may even
    // be used before the dynamic initialization stage.  Therefore we
    // must be able to initialize a static mutex object at link time.
    // This means MutexBase has to be a POD and its member variables
    // have to be public.
    /// The underlying pthread mutex.
    pub mutex: pthread_mutex_t,
    /// has_owner indicates whether the owner field below contains a valid thread
    /// ID and is therefore safe to inspect (e.g., to use in pthread_equal()). All
    /// accesses to the owner field should be protected by a check of this field.
    /// An alternative might be to memset() owner to all zeros, but there's no
    /// guarantee that a zero'd pthread_t is necessarily invalid or even different
    /// from pthread_self().
    pub has_owner: bool,
    /// The thread holding the mutex.
    pub owner: usize,
}

impl MutexBase {
    /// Acquires this mutex.
    #[inline]
    pub unsafe fn lock(this: *mut Self) {
        let gtest_error = pthread_mutex_lock(&raw mut (*this).mutex);
        if gtest_error != 0 {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1716,
                );
                basic_ostream::shl_i32(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"pthread_mutex_lock(&mutex_)".as_ptr()),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                );
            }
        }
        (*this).owner = pthread_self();
        (*this).has_owner = true;
    }

    /// Releases this mutex.
    #[inline]
    pub unsafe fn unlock(this: *mut Self) {
        // Since the lock is being released the owner field should no longer be
        // considered valid. We don't protect writing to has_owner here, as it's
        // the caller's responsibility to ensure that the current thread holds the
        // mutex when this is called.
        (*this).has_owner = false;
        let gtest_error = pthread_mutex_unlock(&raw mut (*this).mutex);
        if gtest_error != 0 {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1728,
                );
                basic_ostream::shl_i32(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"pthread_mutex_unlock(&mutex_)".as_ptr()),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                );
            }
        }
    }

    /// Does nothing if the current thread holds the mutex. Otherwise, crashes
    /// with high probability.
    #[inline]
    pub unsafe fn assert_held(this: *const Self) {
        if !is_true((*this).has_owner && pthread_equal((*this).owner, pthread_self()) != 0) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1734,
                );
                basic_ostream::shl_void(
                    print_str(
                        print_str(
                            GTestLog::get_stream(t.live()),
                            c"Condition has_owner_ && pthread_equal(owner_, pthread_self()) failed. ".as_ptr(),
                        ),
                        c"The current thread is not holding the mutex @".as_ptr(),
                    ),
                    this as *const rt::c_void,
                );
            }
        }
    }
}

/// The Mutex class can only be used for mutexes created at runtime. It
/// shares its API with MutexBase otherwise.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex {
    pub base: MutexBase,
}

impl Mutex {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        let gtest_error = pthread_mutex_init(&raw mut (*this).base.mutex, std::ptr::null::<pthread_mutexattr_t>());
        if gtest_error != 0 {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1775,
                );
                basic_ostream::shl_i32(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"pthread_mutex_init(&mutex_, nullptr)".as_ptr()),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                );
            }
        }
        (*this).base.has_owner = false;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let gtest_error = pthread_mutex_destroy(&raw mut (*this).base.mutex);
        if gtest_error != 0 {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1778,
                );
                basic_ostream::shl_i32(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"pthread_mutex_destroy(&mutex_)".as_ptr()),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                );
            }
        }
    }
}

/// We cannot name this class MutexLock because the ctor declaration would
/// conflict with a macro named MutexLock, which is defined on some
/// platforms. That macro is used as a defensive measure to prevent against
/// inadvertent misuses of MutexLock like "MutexLock(&mu)" rather than
/// "MutexLock l(&mu)".  Hence the typedef trick below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTestMutexLock {
    pub mutex: *mut MutexBase,
}

impl GTestMutexLock {
    #[inline]
    pub unsafe fn construct(this: *mut Self, mutex: *mut MutexBase) {
        (*this).mutex = mutex;
        MutexBase::lock((*this).mutex);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MutexBase::unlock((*this).mutex); }
}

impl rt::Destroy for GTestMutexLock {
    #[inline(always)]
    unsafe fn destroy(this: *mut GTestMutexLock) { GTestMutexLock::destroy(this) }
}

// Helpers for ThreadLocal.

/// pthread_key_create() requires delete_thread_local_value() to have
/// C-linkage.  Therefore it cannot be templatized to access
/// ThreadLocal<T>.  Hence the need for class
/// ThreadLocalValueHolderBase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalValueHolderBase {
    pub vptr: *const rt::Table,
}

impl ThreadLocalValueHolderBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const THREAD_LOCAL_VALUE_HOLDER_BASE_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalValueHolderBaseVtable {
    pub destroy: unsafe fn(*mut ThreadLocalValueHolderBase),
    pub delete: unsafe fn(*mut ThreadLocalValueHolderBase),
}

pub static THREAD_LOCAL_VALUE_HOLDER_BASE_VTABLE: rt::Const<(rt::VTable<ThreadLocalValueHolderBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadLocalValueHolderBaseVtable {
            destroy: ThreadLocalValueHolderBase::destroy,
            delete: |p0| unsafe {
                ThreadLocalValueHolderBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[inline]
pub unsafe fn delete_thread_local_value(value_holder: *mut rt::c_void) {
    if !(value_holder as *mut ThreadLocalValueHolderBase).is_null() {
        ((**(value_holder as *const *const ThreadLocalValueHolderBaseVtable)).delete)(
            value_holder as *mut ThreadLocalValueHolderBase,
        );
    }
}

/// Implements thread-local storage on pthreads-based systems.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal<T> {
    /// A key pthreads uses for looking up per-thread values.
    pub key: u32,
    pub default_factory: unique_ptr<ValueHolderFactory<T>, default_delete<ValueHolderFactory<T>>>,
    pub _of: std::marker::PhantomData<T>,
}

/// Holds a value of type T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalValueHolder<T> {
    pub base: ThreadLocalValueHolderBase,
    pub value: T,
}

impl ThreadLocalValueHolder<VectorTraceInfo> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ThreadLocalValueHolderBase::new(), value: VectorTraceInfo::new() };
        this.base.vptr = &raw const VALUE_HOLDER_TRACE_INFO_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const VALUE_HOLDER_TRACE_INFO_VTABLE.0.0.slots as *const rt::Table;
        VectorTraceInfo::destroy_2(&raw mut (*this).value);
        ThreadLocalValueHolderBase::destroy(this as *mut ThreadLocalValueHolderBase);
    }
}

impl ThreadLocalValueHolder<*mut Sequence> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ThreadLocalValueHolderBase::new(), value: std::ptr::null_mut::<Sequence>() };
        this.base.vptr = &raw const VALUE_HOLDER_SEQUENCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ThreadLocalValueHolderBase::destroy(this as *mut ThreadLocalValueHolderBase);
    }
}

impl ThreadLocalValueHolder<*mut TestPartResultReporterInterface> {
    #[inline]
    pub unsafe fn with_value(value: *mut TestPartResultReporterInterface) -> Self {
        let mut this = Self { base: ThreadLocalValueHolderBase::new(), value };
        this.base.vptr =
            &raw const VALUE_HOLDER_TEST_PART_RESULT_REPORTER_INTERFACE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ThreadLocalValueHolderBase::destroy(this as *mut ThreadLocalValueHolderBase);
    }
}

impl<T: Copy> ThreadLocalValueHolder<T> {
    #[inline]
    pub unsafe fn pointer(this: *mut Self) -> *mut T { &raw mut (*this).value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueHolderVtable<T> {
    pub destroy: unsafe fn(*mut ThreadLocalValueHolder<T>),
    pub delete: unsafe fn(*mut ThreadLocalValueHolder<T>),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueHolderFactory<T> {
    pub vptr: *const rt::Table,
    pub _of: std::marker::PhantomData<T>,
}

impl ValueHolderFactory<VectorTraceInfo> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const VALUE_HOLDER_FACTORY_TRACE_INFO_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl ValueHolderFactory<*mut Sequence> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const VALUE_HOLDER_FACTORY_SEQUENCE_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl ValueHolderFactory<*mut TestPartResultReporterInterface> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const VALUE_HOLDER_FACTORY_TEST_PART_RESULT_REPORTER_INTERFACE_VTABLE.0.0.slots
                as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueHolderFactoryVtable<T> {
    pub destroy: unsafe fn(*mut ValueHolderFactory<T>),
    pub delete: unsafe fn(*mut ValueHolderFactory<T>),
    pub make_new_holder: unsafe fn(*const ValueHolderFactory<T>) -> *mut ThreadLocalValueHolder<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValueHolderFactory<T> {
    pub base: ValueHolderFactory<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl DefaultValueHolderFactory<VectorTraceInfo> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ValueHolderFactory::<VectorTraceInfo>::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const DEFAULT_VALUE_HOLDER_FACTORY_TRACE_INFO_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn make_new_holder(this: *const Self) -> *mut ThreadLocalValueHolder<VectorTraceInfo> {
        rt::new_at(
            rt::operator_new(size_of::<ThreadLocalValueHolder<VectorTraceInfo>>())
                as *mut ThreadLocalValueHolder<VectorTraceInfo>,
            ThreadLocalValueHolder::<VectorTraceInfo>::new(),
        )
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ValueHolderFactory::<VectorTraceInfo>::destroy(this as *mut ValueHolderFactory<VectorTraceInfo>);
    }
}

impl DefaultValueHolderFactory<*mut Sequence> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ValueHolderFactory::<*mut Sequence>::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const DEFAULT_VALUE_HOLDER_FACTORY_SEQUENCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn make_new_holder(this: *const Self) -> *mut ThreadLocalValueHolder<*mut Sequence> {
        rt::new_at(
            rt::operator_new(size_of::<ThreadLocalValueHolder<*mut Sequence>>())
                as *mut ThreadLocalValueHolder<*mut Sequence>,
            ThreadLocalValueHolder::<*mut Sequence>::new(),
        )
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ValueHolderFactory::<*mut Sequence>::destroy(this as *mut ValueHolderFactory<*mut Sequence>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValueHolderFactoryVtable<T> {
    pub destroy: unsafe fn(*mut DefaultValueHolderFactory<T>),
    pub delete: unsafe fn(*mut DefaultValueHolderFactory<T>),
    pub make_new_holder: unsafe fn(*const DefaultValueHolderFactory<T>) -> *mut ThreadLocalValueHolder<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceValueHolderFactory {
    pub base: ValueHolderFactory<*mut TestPartResultReporterInterface>,
    /// The value for each thread.
    pub value: *mut TestPartResultReporterInterface,
}

impl InstanceValueHolderFactory {
    #[inline]
    pub unsafe fn new(value: *mut TestPartResultReporterInterface) -> Self {
        let mut this = Self { base: ValueHolderFactory::<*mut TestPartResultReporterInterface>::new(), value };
        this.base.vptr = &raw const INSTANCE_VALUE_HOLDER_FACTORY_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn make_new_holder(
        this: *const Self,
    ) -> *mut ThreadLocalValueHolder<*mut TestPartResultReporterInterface> {
        rt::new_at(
            rt::operator_new(size_of::<ThreadLocalValueHolder<*mut TestPartResultReporterInterface>>())
                as *mut ThreadLocalValueHolder<*mut TestPartResultReporterInterface>,
            ThreadLocalValueHolder::<*mut TestPartResultReporterInterface>::with_value((*this).value),
        )
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ValueHolderFactory::<*mut TestPartResultReporterInterface>::destroy(
            this as *mut ValueHolderFactory<*mut TestPartResultReporterInterface>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceValueHolderFactoryVtable {
    pub destroy: unsafe fn(*mut InstanceValueHolderFactory),
    pub delete: unsafe fn(*mut InstanceValueHolderFactory),
    pub make_new_holder: unsafe fn(
        *const InstanceValueHolderFactory,
    ) -> *mut ThreadLocalValueHolder<*mut TestPartResultReporterInterface>,
}

impl<T: Copy> ThreadLocal<T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        DefaultValueHolderFactory<T>: New,
    {
        Self {
            key: Self::create_key(),
            default_factory: unique_ptr::<ValueHolderFactory<T>, default_delete<ValueHolderFactory<T>>>::with_p(
                rt::new_at(
                    rt::operator_new(size_of::<DefaultValueHolderFactory<T>>()) as *mut DefaultValueHolderFactory<T>,
                    <DefaultValueHolderFactory<T> as New>::new(),
                ) as *mut ValueHolderFactory<T>,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // Destroys the managed object for the current thread, if any.
        delete_thread_local_value(pthread_getspecific((*this).key));
        // Releases resources associated with the key.  This will *not*
        // delete managed objects for other threads.
        let gtest_error = pthread_key_delete((*this).key);
        if gtest_error != 0 {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1837,
                );
                basic_ostream::shl_i32(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"pthread_key_delete(key_)".as_ptr()),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                );
            }
        }
        unique_ptr::<ValueHolderFactory<T>, default_delete<ValueHolderFactory<T>>>::destroy::<(), (), ()>(
            &raw mut (*this).default_factory,
        );
    }

    #[inline]
    pub unsafe fn pointer<U: Copy>(this: *mut Self) -> *mut T
    where
        U: MakeNewHolder<T>,
    {
        Self::get_or_create_value::<U>(this)
    }

    #[inline]
    pub unsafe fn create_key() -> u32 {
        let mut key: u32 = 0;
        // When a thread exits, delete_thread_local_value() will be called on
        // the object managed for that thread.
        let gtest_error = pthread_key_create(
            &raw mut key,
            rt::c_callback(Some(delete_thread_local_value as unsafe fn(*mut rt::c_void))),
        );
        if gtest_error != 0 {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1865,
                );
                basic_ostream::shl_i32(
                    print_str(
                        print_str(
                            GTestLog::get_stream(t.live()),
                            c"pthread_key_create(&key, &DeleteThreadLocalValue)".as_ptr(),
                        ),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                );
            }
        }
        key
    }

    #[inline]
    pub unsafe fn get_or_create_value<U: Copy>(this: *const Self) -> *mut T
    where
        U: MakeNewHolder<T>,
    {
        let holder = pthread_getspecific((*this).key) as *mut ThreadLocalValueHolderBase;
        if !holder.is_null() {
            return ThreadLocalValueHolder::<T>::pointer(checked_downcast_to_actual_type::<
                ThreadLocalValueHolderBase,
                ThreadLocalValueHolder<T>,
            >(holder));
        }
        let object = (*this).default_factory.arrow() as *const ValueHolderFactory<T>;
        let new_holder: *mut ThreadLocalValueHolder<T> = <U as MakeNewHolder<T>>::make_new_holder(object as *const U);
        let holder_base = new_holder as *mut ThreadLocalValueHolderBase;
        let gtest_error = pthread_setspecific((*this).key, holder_base as *const rt::c_void);
        if gtest_error != 0 {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".as_ptr(),
                    1878,
                );
                basic_ostream::shl_i32(
                    print_str(
                        print_str(GTestLog::get_stream(t.live()), c"pthread_setspecific(key_, holder_base)".as_ptr()),
                        c"failed with error ".as_ptr(),
                    ),
                    gtest_error,
                );
            }
        }
        ThreadLocalValueHolder::<T>::pointer(new_holder)
    }
}

impl ThreadLocal<*mut TestPartResultReporterInterface> {
    #[inline]
    pub unsafe fn with_value(value: *const *mut TestPartResultReporterInterface) -> Self {
        Self {
            key: Self::create_key(),
            default_factory: UniquePtrValueHolderFactory_3::with_p(rt::new_at(
                rt::operator_new(size_of::<InstanceValueHolderFactory>()) as *mut InstanceValueHolderFactory,
                InstanceValueHolderFactory::new(*value),
            )
                as *mut ValueHolderFactory<*mut TestPartResultReporterInterface>),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> ThreadLocal<*mut T> {
    #[inline]
    pub unsafe fn pointer_const<U: Copy>(this: *const Self) -> *const *mut T
    where
        U: MakeNewHolder<*mut T>,
    {
        Self::get_or_create_value::<U>(this)
    }

    #[inline]
    pub unsafe fn get<U: Copy>(this: *const Self) -> *const *mut T
    where
        U: MakeNewHolder<*mut T>,
    {
        Self::pointer_const::<U>(this)
    }

    #[inline]
    pub unsafe fn set<U: Copy>(this: *mut Self, value: *mut T)
    where
        U: MakeNewHolder<*mut T>,
    {
        *Self::pointer::<U>(this) = value;
    }
}

pub static VALUE_HOLDER_TRACE_INFO_VTABLE: rt::Const<(rt::VTable<ValueHolderVtable<VectorTraceInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueHolderVtable::<VectorTraceInfo> {
            destroy: ThreadLocalValueHolder::<VectorTraceInfo>::destroy,
            delete: |p0| unsafe {
                ThreadLocalValueHolder::<VectorTraceInfo>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

pub static VALUE_HOLDER_SEQUENCE_VTABLE: rt::Const<(rt::VTable<ValueHolderVtable<*mut Sequence>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueHolderVtable::<*mut Sequence> {
            destroy: ThreadLocalValueHolder::<*mut Sequence>::destroy,
            delete: |p0| unsafe {
                ThreadLocalValueHolder::<*mut Sequence>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

pub static VALUE_HOLDER_TEST_PART_RESULT_REPORTER_INTERFACE_VTABLE: rt::Const<(
    rt::VTable<ValueHolderVtable<*mut TestPartResultReporterInterface>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueHolderVtable::<*mut TestPartResultReporterInterface> {
        destroy: ThreadLocalValueHolder::<*mut TestPartResultReporterInterface>::destroy,
        delete: |p0| unsafe {
            ThreadLocalValueHolder::<*mut TestPartResultReporterInterface>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

pub static VALUE_HOLDER_FACTORY_TRACE_INFO_VTABLE: rt::Const<(rt::VTable<ValueHolderFactoryVtable<VectorTraceInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueHolderFactoryVtable::<VectorTraceInfo> {
            destroy: ValueHolderFactory::<VectorTraceInfo>::destroy,
            delete: |p0| unsafe {
                ValueHolderFactory::<VectorTraceInfo>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            make_new_holder: |p0| rt::pure_virtual(),
        },
    },));

pub static VALUE_HOLDER_FACTORY_SEQUENCE_VTABLE: rt::Const<(rt::VTable<ValueHolderFactoryVtable<*mut Sequence>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueHolderFactoryVtable::<*mut Sequence> {
            destroy: ValueHolderFactory::<*mut Sequence>::destroy,
            delete: |p0| unsafe {
                ValueHolderFactory::<*mut Sequence>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            make_new_holder: |p0| rt::pure_virtual(),
        },
    },));

pub static VALUE_HOLDER_FACTORY_TEST_PART_RESULT_REPORTER_INTERFACE_VTABLE: rt::Const<(
    rt::VTable<ValueHolderFactoryVtable<*mut TestPartResultReporterInterface>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueHolderFactoryVtable::<*mut TestPartResultReporterInterface> {
        destroy: ValueHolderFactory::<*mut TestPartResultReporterInterface>::destroy,
        delete: |p0| unsafe {
            ValueHolderFactory::<*mut TestPartResultReporterInterface>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        make_new_holder: |p0| rt::pure_virtual(),
    },
},));

pub static DEFAULT_VALUE_HOLDER_FACTORY_TRACE_INFO_VTABLE: rt::Const<(
    rt::VTable<DefaultValueHolderFactoryVtable<VectorTraceInfo>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultValueHolderFactoryVtable::<VectorTraceInfo> {
        destroy: DefaultValueHolderFactory::<VectorTraceInfo>::destroy,
        delete: |p0| unsafe {
            DefaultValueHolderFactory::<VectorTraceInfo>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        make_new_holder: DefaultValueHolderFactory::<VectorTraceInfo>::make_new_holder,
    },
},));

pub static DEFAULT_VALUE_HOLDER_FACTORY_SEQUENCE_VTABLE: rt::Const<(
    rt::VTable<DefaultValueHolderFactoryVtable<*mut Sequence>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultValueHolderFactoryVtable::<*mut Sequence> {
        destroy: DefaultValueHolderFactory::<*mut Sequence>::destroy,
        delete: |p0| unsafe {
            DefaultValueHolderFactory::<*mut Sequence>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        make_new_holder: DefaultValueHolderFactory::<*mut Sequence>::make_new_holder,
    },
},));

pub static INSTANCE_VALUE_HOLDER_FACTORY_VTABLE: rt::Const<(rt::VTable<InstanceValueHolderFactoryVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InstanceValueHolderFactoryVtable {
            destroy: InstanceValueHolderFactory::destroy,
            delete: |p0| unsafe {
                InstanceValueHolderFactory::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            make_new_holder: InstanceValueHolderFactory::make_new_holder,
        },
    },));

impl rt::Destroy for ThreadLocal<*mut Sequence> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadLocal<*mut Sequence>) { ThreadLocal::<*mut Sequence>::destroy(this) }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl New for DefaultValueHolderFactory<VectorTraceInfo> {
    #[inline(always)]
    unsafe fn new() -> Self { DefaultValueHolderFactory::<VectorTraceInfo>::new() }
}

impl New for DefaultValueHolderFactory<*mut Sequence> {
    #[inline(always)]
    unsafe fn new() -> Self { DefaultValueHolderFactory::<*mut Sequence>::new() }
}

pub trait MakeNewHolder<T>: Sized {
    unsafe fn make_new_holder(this: *const Self) -> *mut ThreadLocalValueHolder<T>;
}

impl MakeNewHolder<VectorTraceInfo> for DefaultValueHolderFactory<VectorTraceInfo> {
    #[inline(always)]
    unsafe fn make_new_holder(this: *const Self) -> *mut ThreadLocalValueHolder<VectorTraceInfo> {
        DefaultValueHolderFactory::<VectorTraceInfo>::make_new_holder(this)
    }
}

impl MakeNewHolder<*mut Sequence> for DefaultValueHolderFactory<*mut Sequence> {
    #[inline(always)]
    unsafe fn make_new_holder(this: *const Self) -> *mut ThreadLocalValueHolder<*mut Sequence> {
        DefaultValueHolderFactory::<*mut Sequence>::make_new_holder(this)
    }
}

impl MakeNewHolder<*mut TestPartResultReporterInterface> for InstanceValueHolderFactory {
    #[inline(always)]
    unsafe fn make_new_holder(this: *const Self) -> *mut ThreadLocalValueHolder<*mut TestPartResultReporterInterface> {
        InstanceValueHolderFactory::make_new_holder(this)
    }
}

// Utilities for char.

// isspace(int ch) and friends accept an unsigned char or EOF.  char
// may be signed, depending on the compiler (or compiler flags).
// Therefore we need to cast a char to unsigned char before calling
// isspace(), etc.

#[inline]
pub unsafe fn is_alpha(ch: i8) -> bool { isalpha(ch as u8 as i32) != 0 }

#[inline]
pub unsafe fn is_al_num(ch: i8) -> bool { isalnum(ch as u8 as i32) != 0 }

#[inline]
pub unsafe fn is_digit(ch: i8) -> bool { isdigit(ch as u8 as i32) != 0 }

#[inline]
pub unsafe fn is_lower(ch: i8) -> bool { islower(ch as u8 as i32) != 0 }

#[inline]
pub unsafe fn is_space(ch: i8) -> bool { isspace(ch as u8 as i32) != 0 }

#[inline]
pub unsafe fn is_upper(ch: i8) -> bool { isupper(ch as u8 as i32) != 0 }

#[inline]
pub unsafe fn is_x_digit(ch: i8) -> bool { isxdigit(ch as u8 as i32) != 0 }

#[inline]
pub unsafe fn is_x_digit_u8(ch: u8) -> bool { isxdigit(ch as i32) != 0 }

#[inline]
pub unsafe fn is_x_digit_u16(ch: u16) -> bool {
    let low_byte = ch as u8;
    ch as i32 == low_byte as i32 && isxdigit(low_byte as i32) != 0
}

#[inline]
pub unsafe fn is_x_digit_u32(ch: u32) -> bool {
    let low_byte = ch as u8;
    ch == low_byte as u32 && isxdigit(low_byte as i32) != 0
}

#[inline]
pub unsafe fn is_x_digit_i32(ch: i32) -> bool {
    let low_byte = ch as u8;
    ch == low_byte as i32 && isxdigit(low_byte as i32) != 0
}

#[inline]
pub unsafe fn to_lower(ch: i8) -> i8 { tolower(ch as u8 as i32) as i8 }

#[inline]
pub unsafe fn to_upper(ch: i8) -> i8 { toupper(ch as u8 as i32) as i8 }

#[inline]
pub unsafe fn strip_trailing_spaces(ret: *mut basic_string<i8>, str_: *mut basic_string<i8>) {
    let mut it = <basic_string<i8>>::end(str_);
    while !eq_wrap_iter::<i8>(it, <basic_string<i8>>::begin(str_))
        && is_space(*(*__wrap_iter::<*mut i8>::dec(&raw mut it)).deref())
    {
        it = <basic_string<i8>>::erase(str_, __wrap_iter::<*const i8>::from_ptr(it));
    }
    <basic_string<i8>>::construct_move(ret, str_);
}

#[inline]
pub unsafe fn file_no(file: *mut IOFILE) -> i32 { fileno(file) }

#[inline]
pub unsafe fn stat(path: *const i8, buf: *mut crate::lib::x86_64_linux_gnu::bits::stat::stat) -> i32 {
    crate::lib::x86_64_linux_gnu::sys::stat::stat(path, buf)
}

#[inline]
pub unsafe fn is_dir(st: *const crate::lib::x86_64_linux_gnu::bits::stat::stat) -> bool {
    ((*st).st_mode & 0o170000) == 0o040000
}

#[inline]
pub unsafe fn do_is_atty(fd: i32) -> i32 { isatty(fd) }

#[inline]
pub unsafe fn str_case_cmp(s1: *const i8, s2: *const i8) -> i32 { strcasecmp(s1, s2) }

#[inline]
pub unsafe fn is_atty(fd: i32) -> i32 {
    // do_is_atty might change errno (for example ENOTTY in case you redirect stdout
    // to a file on Linux), which is unexpected, so save the previous value, and
    // restore it after the call.
    let saved_errno = *__errno_location();
    let is_atty_value = do_is_atty(fd);
    *__errno_location() = saved_errno;
    is_atty_value
}

#[inline]
pub unsafe fn f_open(path: *const i8, mode: *const i8) -> *mut IOFILE { fopen(path, mode) }

#[inline]
pub unsafe fn fd_open(fd: i32, mode: *const i8) -> *mut IOFILE { fdopen(fd, mode) }

#[inline]
pub unsafe fn f_close(fp: *mut IOFILE) -> i32 { fclose(fp) }

#[inline]
pub unsafe fn read(fd: i32, buf: *mut rt::c_void, count: u32) -> i32 { unistd::read(fd, buf, count as usize) as i32 }

#[inline]
pub unsafe fn write(fd: i32, buf: *const rt::c_void, count: u32) -> i32 {
    imports::write(fd, buf, count as usize) as i32
}

#[inline]
pub unsafe fn close(fd: i32) -> i32 { imports::close(fd) }

#[inline]
pub unsafe fn str_error(errnum: i32) -> *const i8 { strerror(errnum) }

#[inline]
pub unsafe fn get_env(name: *const i8) -> *const i8 { getenv(name) }

#[inline]
pub unsafe fn abort() -> ! { imports::abort() }
