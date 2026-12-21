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

use std::marker::PhantomData;
use std::ptr;
use crate::imports;
use crate::imports::{
    __errno_location, cerr, fclose, fdopen, fflush, fileno, fopen, getenv, isatty, pthread_getspecific,
    pthread_key_create, pthread_key_delete, pthread_mutex_destroy, pthread_mutex_init, pthread_mutex_lock,
    pthread_mutex_unlock, pthread_self, pthread_setspecific, strcasecmp, strerror,
};
use crate::lib::ctype::{isalnum, isalpha, isdigit, islower, isspace, isupper, isxdigit, tolower, toupper};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{UniquePtrValueHolderFactory_3, allocator, default_delete, unique_ptr};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::pthread::pthread_equal;
use crate::lib::regex::regex;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::unistd;
use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::pthread_mutex_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Sequence;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultReporterInterface;
use crate::third_party::googletest::src::googletest::src::gtest::is_true;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
use rt::{Place as _, Ptr, Text as _};

/// A simple C++ wrapper for <regex.h> or <regex>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE {
    pub pattern: string,
    pub is_valid: bool,
    pub regex: regex,
}

impl RE {
    /// Constructs an RE from a string.
    /// NOLINT
    #[inline]
    pub unsafe fn construct(&self, regex: Ptr<string>) {
        self.m().pattern = string::new();
        self.regex.construct();
        self.init(regex.c_str());
    }

    /// Returns the string representation of the regex.
    #[inline]
    pub unsafe fn pattern(&self) -> Ptr<i8> { self.pattern.c_str() }

    /// full_match(str, re) returns true if and only if regular expression re
    /// matches the entire str.
    /// partial_match(str, re) returns true if and only if regular expression re
    /// matches a substring of str (including str itself).
    #[inline]
    pub unsafe fn full_match(str_: Ptr<string>, re: Ptr<Self>) -> bool { Self::full_match_str(str_.c_str(), re) }

    #[inline]
    pub unsafe fn partial_match(str_: Ptr<string>, re: Ptr<Self>) -> bool { Self::partial_match_str(str_.c_str(), re) }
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
    pub unsafe fn get_stream(&self) -> Ptr<ostream> { cerr.p() }
}

impl rt::Destroy for GTestLog {
    #[inline(always)]
    unsafe fn destroy(this: *mut GTestLog) { GTestLog::destroy(&*this) }
}

#[inline]
pub unsafe fn flush_info_log() { fflush(ptr::null_mut()); }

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
    ($condition:expr, $text:literal, $n:literal, $text_2:literal) => {
        if !crate::third_party::googletest::src::googletest::src::gtest::is_true($condition) {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::GTestLog, t = crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::GTestLog::construct(crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::GTestLogSeverity::GTEST_FATAL, $text.p(), $n));
            crate::lib::ostream::print_str(t.get_stream(), $text_2.p());
        }
    };
}
pub(crate) use gtest_check_;

// An all-mode assert to verify that the given POSIX-style function
// call returns 0 (indicating success).  Known limitation: this
// doesn't expand to a balanced 'if' statement, so enclose the macro
// in {} if you need to use it as the only statement in an 'if'
// branch.
macro_rules! gtest_check_posix_success_ {
    ($posix_call:expr, $n:literal, $text:literal) => {
        let gtest_error = $posix_call;
        if gtest_error != 0 {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::GTestLog, t = crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::GTestLog::construct(crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::GTestLogSeverity::GTEST_FATAL, c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".p(), $n));
            crate::lib::ostream::print_str(crate::lib::ostream::print_str(t.get_stream(), $text.p()), c"failed with error ".p()).shl_i32(gtest_error);
        }
    };
}
pub(crate) use gtest_check_posix_success_;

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
pub unsafe fn checked_downcast_to_actual_type<Derived: Copy, Base: Copy>(base: Ptr<Base>) -> Ptr<Derived> {
    base.cast()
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
    pub unsafe fn lock(&self) {
        gtest_check_posix_success_!(pthread_mutex_lock(self.mutex.p().raw()), 1716, c"pthread_mutex_lock(&mutex_)");
        self.m().owner = pthread_self();
        self.m().has_owner = true;
    }

    /// Releases this mutex.
    #[inline]
    pub unsafe fn unlock(&self) {
        // Since the lock is being released the owner field should no longer be
        // considered valid. We don't protect writing to has_owner here, as it's
        // the caller's responsibility to ensure that the current thread holds the
        // mutex when this is called.
        self.m().has_owner = false;
        gtest_check_posix_success_!(pthread_mutex_unlock(self.mutex.p().raw()), 1728, c"pthread_mutex_unlock(&mutex_)");
    }

    /// Does nothing if the current thread holds the mutex. Otherwise, crashes
    /// with high probability.
    #[inline]
    pub unsafe fn assert_held(&self) {
        if !is_true(self.has_owner && pthread_equal(self.owner, pthread_self()) != 0) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/internal/gtest-port.h".p(),
                    1734
                )
            );
            print_str(
                print_str(
                    t.get_stream(),
                    c"Condition has_owner_ && pthread_equal(owner_, pthread_self()) failed. ".p(),
                ),
                c"The current thread is not holding the mutex @".p(),
            )
            .shl_void(self.p().cast());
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

rt::derives!(Mutex, base: MutexBase);

impl Mutex {
    #[inline]
    pub unsafe fn construct(&self) {
        gtest_check_posix_success_!(
            pthread_mutex_init(self.mutex.p().raw(), ptr::null()),
            1775,
            c"pthread_mutex_init(&mutex_, nullptr)"
        );
        self.m().has_owner = false;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        gtest_check_posix_success_!(
            pthread_mutex_destroy(self.mutex.p().raw()),
            1778,
            c"pthread_mutex_destroy(&mutex_)"
        );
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
    pub mutex: Ptr<MutexBase>,
}

impl GTestMutexLock {
    #[inline]
    pub unsafe fn construct(&self, mutex: Ptr<MutexBase>) {
        self.m().mutex = mutex;
        self.mutex.lock();
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.mutex.unlock(); }
}

impl rt::Destroy for GTestMutexLock {
    #[inline(always)]
    unsafe fn destroy(this: *mut GTestMutexLock) { GTestMutexLock::destroy(&*this) }
}

// Helpers for ThreadLocal.

/// pthread_key_create() requires delete_thread_local_value() to have
/// C-linkage.  Therefore it cannot be templatized to access
/// ThreadLocal<T>.  Hence the need for class
/// ThreadLocalValueHolderBase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalValueHolderBase {
    pub vptr: Ptr<rt::Table>,
}

impl ThreadLocalValueHolderBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(THREAD_LOCAL_VALUE_HOLDER_BASE_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ThreadLocalValueHolderBaseVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
        type_info: ptr::null(),
        slots: ThreadLocalValueHolderBaseVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[inline]
pub unsafe fn delete_thread_local_value(value_holder: Ptr<rt::c_void>) {
    if !value_holder.cast::<ThreadLocalValueHolderBase>().is_null() {
        value_holder.cast::<ThreadLocalValueHolderBase>().delete();
    }
}

pub unsafe fn delete_thread_local_value_plain(p0: *mut rt::c_void) { delete_thread_local_value(Ptr::new(p0)) }

/// Implements thread-local storage on pthreads-based systems.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocal<T> {
    /// A key pthreads uses for looking up per-thread values.
    pub key: u32,
    pub default_factory: unique_ptr<ValueHolderFactory<T>, default_delete<ValueHolderFactory<T>>>,
    pub _of: PhantomData<T>,
}

/// Holds a value of type T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalValueHolder<T> {
    pub base: ThreadLocalValueHolderBase,
    pub value: T,
}

rt::derives!([T: Copy] ThreadLocalValueHolder<T>, base: ThreadLocalValueHolderBase);

impl ThreadLocalValueHolder<vector<TraceInfo, allocator<TraceInfo>>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ThreadLocalValueHolderBase::new(), value: vector::new() };
        this.vptr = Ptr::new(rt::table!(THREAD_LOCAL_VALUE_HOLDER_TRACE_INFO_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(THREAD_LOCAL_VALUE_HOLDER_TRACE_INFO_VTABLE));
        self.value.destroy_2();
        ThreadLocalValueHolderBase::destroy(self);
    }
}

impl ThreadLocalValueHolder<Ptr<Sequence>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ThreadLocalValueHolderBase::new(), value: Ptr::null() };
        this.vptr = Ptr::new(rt::table!(THREAD_LOCAL_VALUE_HOLDER_SEQUENCE_VTABLE));
        this
    }
}

impl ThreadLocalValueHolder<Ptr<TestPartResultReporterInterface>> {
    #[inline]
    pub unsafe fn with_value(value: Ptr<TestPartResultReporterInterface>) -> Self {
        let mut this = Self { base: ThreadLocalValueHolderBase::new(), value };
        this.vptr = Ptr::new(rt::table!(THREAD_LOCAL_VALUE_HOLDER_TEST_PART_RESULT_REPORTER_INTERFACE_VTABLE));
        this
    }
}

impl<T: Copy> ThreadLocalValueHolder<T> {
    #[inline]
    pub unsafe fn pointer(&self) -> Ptr<T> { self.value.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalValueHolderVtable<T> {
    pub destroy: unsafe fn(*mut ThreadLocalValueHolder<T>),
    pub delete: unsafe fn(*mut ThreadLocalValueHolder<T>),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueHolderFactory<T> {
    pub vptr: Ptr<rt::Table>,
    pub _of: PhantomData<T>,
}

impl ValueHolderFactory<vector<TraceInfo, allocator<TraceInfo>>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(VALUE_HOLDER_FACTORY_TRACE_INFO_VTABLE)), _of: PhantomData }
    }
}

impl ValueHolderFactory<Ptr<Sequence>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(VALUE_HOLDER_FACTORY_SEQUENCE_VTABLE)), _of: PhantomData }
    }
}

impl ValueHolderFactory<Ptr<TestPartResultReporterInterface>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(VALUE_HOLDER_FACTORY_TEST_PART_RESULT_REPORTER_INTERFACE_VTABLE)),
            _of: PhantomData,
        }
    }
}

impl<T: Copy> ValueHolderFactory<T> {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ValueHolderFactoryVtable<T>>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] DefaultValueHolderFactory<T>, base: ValueHolderFactory<T>);

impl DefaultValueHolderFactory<vector<TraceInfo, allocator<TraceInfo>>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: ValueHolderFactory::<vector<TraceInfo, allocator<TraceInfo>>>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(DEFAULT_VALUE_HOLDER_FACTORY_TRACE_INFO_VTABLE));
        this
    }
}

impl DefaultValueHolderFactory<Ptr<Sequence>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ValueHolderFactory::<Ptr<Sequence>>::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(DEFAULT_VALUE_HOLDER_FACTORY_SEQUENCE_VTABLE));
        this
    }
}

impl<T: Copy> DefaultValueHolderFactory<T> {
    #[inline]
    pub unsafe fn make_new_holder(&self) -> Ptr<ThreadLocalValueHolder<T>>
    where
        ThreadLocalValueHolder<T>: New,
    {
        rt::new_at(
            rt::operator_new(size_of::<ThreadLocalValueHolder<T>>()).cast::<ThreadLocalValueHolder<T>>(),
            <ThreadLocalValueHolder<T> as New>::new(),
        )
    }

    #[inline]
    pub unsafe fn destroy(&self) { ValueHolderFactory::<T>::destroy(self); }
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
    pub base: ValueHolderFactory<Ptr<TestPartResultReporterInterface>>,
    /// The value for each thread.
    pub value: Ptr<TestPartResultReporterInterface>,
}

rt::derives!(InstanceValueHolderFactory, base: ValueHolderFactory<Ptr<TestPartResultReporterInterface>>);

impl InstanceValueHolderFactory {
    #[inline]
    pub unsafe fn new(value: Ptr<TestPartResultReporterInterface>) -> Self {
        let mut this = Self { base: ValueHolderFactory::<Ptr<TestPartResultReporterInterface>>::new(), value };
        this.vptr = Ptr::new(rt::table!(INSTANCE_VALUE_HOLDER_FACTORY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn make_new_holder(&self) -> Ptr<ThreadLocalValueHolder<Ptr<TestPartResultReporterInterface>>> {
        rt::new_at(
            rt::operator_new(size_of::<ThreadLocalValueHolder<Ptr<TestPartResultReporterInterface>>>())
                .cast::<ThreadLocalValueHolder<Ptr<TestPartResultReporterInterface>>>(),
            ThreadLocalValueHolder::<Ptr<TestPartResultReporterInterface>>::with_value(self.value),
        )
    }

    #[inline]
    pub unsafe fn destroy(&self) { ValueHolderFactory::<Ptr<TestPartResultReporterInterface>>::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceValueHolderFactoryVtable {
    pub destroy: unsafe fn(*mut InstanceValueHolderFactory),
    pub delete: unsafe fn(*mut InstanceValueHolderFactory),
    pub make_new_holder: unsafe fn(
        *const InstanceValueHolderFactory,
    ) -> *mut ThreadLocalValueHolder<Ptr<TestPartResultReporterInterface>>,
}

impl<T: Copy> ThreadLocal<T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        DefaultValueHolderFactory<T>: New_2,
    {
        Self {
            key: Self::create_key(),
            default_factory: unique_ptr::with_ptr(
                rt::new_at(
                    rt::operator_new(size_of::<DefaultValueHolderFactory<T>>()).cast::<DefaultValueHolderFactory<T>>(),
                    <DefaultValueHolderFactory<T> as New_2>::new(),
                )
                .cast(),
            ),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // Destroys the managed object for the current thread, if any.
        delete_thread_local_value(Ptr::new(pthread_getspecific(self.key)));
        // Releases resources associated with the key.  This will *not*
        // delete managed objects for other threads.
        gtest_check_posix_success_!(pthread_key_delete(self.key), 1837, c"pthread_key_delete(key_)");
        self.default_factory.destroy::<(), (), (), ()>();
    }

    #[inline]
    pub unsafe fn pointer_mut<U: Copy>(&self) -> Ptr<T>
    where
        U: MakeNewHolder<T>,
    {
        self.get_or_create_value::<U>()
    }

    #[inline]
    pub unsafe fn create_key() -> u32 {
        let mut key: u32 = 0;
        // When a thread exits, delete_thread_local_value() will be called on
        // the object managed for that thread.
        gtest_check_posix_success_!(
            pthread_key_create(
                key.p().raw(),
                rt::c_callback(Some(delete_thread_local_value_plain as unsafe fn(*mut rt::c_void)))
            ),
            1865,
            c"pthread_key_create(&key, &DeleteThreadLocalValue)"
        );
        key
    }

    #[inline]
    pub unsafe fn get_or_create_value<U: Copy>(&self) -> Ptr<T>
    where
        U: MakeNewHolder<T>,
    {
        let holder = Ptr::new(pthread_getspecific(self.key) as *mut ThreadLocalValueHolderBase);
        if !holder.is_null() {
            return checked_downcast_to_actual_type::<ThreadLocalValueHolder<T>, _>(holder).pointer();
        }
        let new_holder = self.default_factory.arrow().cast::<U>().make_new_holder();
        let holder_base = new_holder.cast::<ThreadLocalValueHolderBase>();
        gtest_check_posix_success_!(
            pthread_setspecific(self.key, holder_base.raw() as *const rt::c_void),
            1878,
            c"pthread_setspecific(key_, holder_base)"
        );
        new_holder.pointer()
    }
}

impl ThreadLocal<Ptr<TestPartResultReporterInterface>> {
    #[inline]
    pub unsafe fn with_value(value: Ptr<Ptr<TestPartResultReporterInterface>>) -> Self {
        Self {
            key: Self::create_key(),
            default_factory: UniquePtrValueHolderFactory_3::with_ptr(
                rt::new_at(
                    rt::operator_new(size_of::<InstanceValueHolderFactory>()).cast::<InstanceValueHolderFactory>(),
                    InstanceValueHolderFactory::new(*value),
                )
                .cast(),
            ),
            _of: PhantomData,
        }
    }
}

impl<T: Copy> ThreadLocal<Ptr<T>> {
    #[inline]
    pub unsafe fn pointer<U: Copy>(&self) -> Ptr<Ptr<T>>
    where
        U: MakeNewHolder<Ptr<T>>,
    {
        self.get_or_create_value::<U>()
    }

    #[inline]
    pub unsafe fn get<U: Copy>(&self) -> Ptr<Ptr<T>>
    where
        U: MakeNewHolder<Ptr<T>>,
    {
        self.pointer::<U>()
    }

    #[inline]
    pub unsafe fn set<U: Copy>(&self, value: Ptr<T>)
    where
        U: MakeNewHolder<Ptr<T>>,
    {
        *self.pointer_mut::<U>().m() = value;
    }
}

impl<T: Copy> ThreadLocalValueHolder<Ptr<T>> {
    #[inline]
    pub unsafe fn destroy(&self) { ThreadLocalValueHolderBase::destroy(self); }
}

pub static THREAD_LOCAL_VALUE_HOLDER_TRACE_INFO_VTABLE: rt::Const<(
    rt::VTable<ThreadLocalValueHolderVtable<vector<TraceInfo, allocator<TraceInfo>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadLocalValueHolderVtable::<vector<TraceInfo, allocator<TraceInfo>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

pub static THREAD_LOCAL_VALUE_HOLDER_SEQUENCE_VTABLE: rt::Const<(
    rt::VTable<ThreadLocalValueHolderVtable<Ptr<Sequence>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadLocalValueHolderVtable::<Ptr<Sequence>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

pub static THREAD_LOCAL_VALUE_HOLDER_TEST_PART_RESULT_REPORTER_INTERFACE_VTABLE: rt::Const<(
    rt::VTable<ThreadLocalValueHolderVtable<Ptr<TestPartResultReporterInterface>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadLocalValueHolderVtable::<Ptr<TestPartResultReporterInterface>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

pub static VALUE_HOLDER_FACTORY_TRACE_INFO_VTABLE: rt::Const<(
    rt::VTable<ValueHolderFactoryVtable<vector<TraceInfo, allocator<TraceInfo>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValueHolderFactoryVtable::<vector<TraceInfo, allocator<TraceInfo>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        make_new_holder: |p0| rt::pure_virtual(),
    },
},));

pub static VALUE_HOLDER_FACTORY_SEQUENCE_VTABLE: rt::Const<(rt::VTable<ValueHolderFactoryVtable<Ptr<Sequence>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValueHolderFactoryVtable::<Ptr<Sequence>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            make_new_holder: |p0| rt::pure_virtual(),
        },
    },));

pub static VALUE_HOLDER_FACTORY_TEST_PART_RESULT_REPORTER_INTERFACE_VTABLE: rt::Const<(
    rt::VTable<ValueHolderFactoryVtable<Ptr<TestPartResultReporterInterface>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValueHolderFactoryVtable::<Ptr<TestPartResultReporterInterface>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        make_new_holder: |p0| rt::pure_virtual(),
    },
},));

pub static DEFAULT_VALUE_HOLDER_FACTORY_TRACE_INFO_VTABLE: rt::Const<(
    rt::VTable<DefaultValueHolderFactoryVtable<vector<TraceInfo, allocator<TraceInfo>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DefaultValueHolderFactoryVtable::<vector<TraceInfo, allocator<TraceInfo>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        make_new_holder: |p0| unsafe {
            let p_ = (*p0).make_new_holder();
            p_.raw()
        },
    },
},));

pub static DEFAULT_VALUE_HOLDER_FACTORY_SEQUENCE_VTABLE: rt::Const<(
    rt::VTable<DefaultValueHolderFactoryVtable<Ptr<Sequence>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DefaultValueHolderFactoryVtable::<Ptr<Sequence>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        make_new_holder: |p0| unsafe {
            let p_ = (*p0).make_new_holder();
            p_.raw()
        },
    },
},));

pub static INSTANCE_VALUE_HOLDER_FACTORY_VTABLE: rt::Const<(rt::VTable<InstanceValueHolderFactoryVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InstanceValueHolderFactoryVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            make_new_holder: |p0| unsafe {
                let p_ = (*p0).make_new_holder();
                p_.raw()
            },
        },
    },));

impl rt::Destroy for ThreadLocal<Ptr<Sequence>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadLocal<Ptr<Sequence>>) { ThreadLocal::<Ptr<Sequence>>::destroy(&*this) }
}

pub trait New_2: Sized {
    unsafe fn new() -> Self;
}

pub trait MakeNewHolder<T>: Sized {
    unsafe fn make_new_holder(&self) -> Ptr<ThreadLocalValueHolder<T>>;
}

rt::forward!(ThreadLocalValueHolder<vector<TraceInfo, allocator<TraceInfo>>> as New: new() -> Self = Self::new);
rt::forward!(ThreadLocalValueHolder<Ptr<Sequence>> as New: new() -> Self = Self::new);
rt::forward!(DefaultValueHolderFactory<vector<TraceInfo, allocator<TraceInfo>>> as New_2: new() -> Self = Self::new);
rt::forward!(DefaultValueHolderFactory<Ptr<Sequence>> as New_2: new() -> Self = Self::new);

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl<T: Copy> MakeNewHolder<T> for DefaultValueHolderFactory<T>
where
    ThreadLocalValueHolder<T>: New,
{
    #[inline(always)]
    unsafe fn make_new_holder(&self) -> Ptr<ThreadLocalValueHolder<T>> {
        DefaultValueHolderFactory::<T>::make_new_holder(self)
    }
}

rt::forward!(InstanceValueHolderFactory as MakeNewHolder<Ptr<TestPartResultReporterInterface>>: make_new_holder(&self) -> Ptr<ThreadLocalValueHolder<Ptr<TestPartResultReporterInterface>>> = Self::make_new_holder);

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
pub unsafe fn strip_trailing_spaces(ret: Ptr<string>, str_: Ptr<string>) {
    let mut it = str_.end_mut();
    while !eq_wrap_iter(it, str_.begin_mut()) && is_space(*(*it.dec()).deref()) {
        it = str_.erase(__wrap_iter::from_ptr(it));
    }
    *ret.m() = string::new_move(str_);
}

#[inline]
pub unsafe fn file_no(file: Ptr<IOFILE>) -> i32 { fileno(file.raw()) }

#[inline]
pub unsafe fn stat(path: Ptr<i8>, buf: Ptr<crate::lib::x86_64_linux_gnu::bits::stat::stat>) -> i32 {
    crate::lib::x86_64_linux_gnu::sys::stat::stat(path.raw(), buf.raw())
}

#[inline]
pub unsafe fn is_dir(st: Ptr<crate::lib::x86_64_linux_gnu::bits::stat::stat>) -> bool {
    (st.st_mode & 0o170000) == 0o040000
}

#[inline]
pub unsafe fn do_is_atty(fd: i32) -> i32 { isatty(fd) }

#[inline]
pub unsafe fn str_case_cmp(s1: Ptr<i8>, s2: Ptr<i8>) -> i32 { strcasecmp(s1.raw(), s2.raw()) }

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
pub unsafe fn f_open(path: Ptr<i8>, mode: Ptr<i8>) -> Ptr<IOFILE> { Ptr::new(fopen(path.raw(), mode.raw())) }

#[inline]
pub unsafe fn fd_open(fd: i32, mode: Ptr<i8>) -> Ptr<IOFILE> { Ptr::new(fdopen(fd, mode.raw())) }

#[inline]
pub unsafe fn f_close(fp: Ptr<IOFILE>) -> i32 { fclose(fp.raw()) }

#[inline]
pub unsafe fn read(fd: i32, buf: Ptr<rt::c_void>, count: u32) -> i32 {
    unistd::read(fd, buf.raw(), count as usize) as i32
}

#[inline]
pub unsafe fn write(fd: i32, buf: Ptr<rt::c_void>, count: u32) -> i32 {
    imports::write(fd, buf.raw(), count as usize) as i32
}

#[inline]
pub unsafe fn close(fd: i32) -> i32 { imports::close(fd) }

#[inline]
pub unsafe fn str_error(errnum: i32) -> Ptr<i8> { Ptr::new(strerror(errnum)) }

#[inline]
pub unsafe fn get_env(name: Ptr<i8>) -> Ptr<i8> { Ptr::new(getenv(name.raw())) }

#[inline]
pub unsafe fn abort() -> ! { imports::abort() }
