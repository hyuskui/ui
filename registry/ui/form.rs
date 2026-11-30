//! Forms for GPUI: typed values, a schema of rules, validation timing, field bindings and
//! async submit actions. What react-hook-form, zod and `useActionState` give a React app.
//!
//! Your own struct holds the values; a `Schema` says what is valid; a `Form` entity tracks
//! errors, touched fields, submits and the pending action:
//!
//! ```ignore
//! #[derive(Clone, Default, Debug, PartialEq)]
//! struct Profile { username: String }
//!
//! // `Schema::<Profile>` names the values type up front: `field!` needs it to read the field.
//! let form = cx.new(|_| {
//!     Form::new(Profile::default())
//!         .schema(Schema::<Profile>::new().field(field!(username), string().min(3, "Too short.")))
//!         .on_success(|values, _, cx| toast(Toast::new("Saved").description(format!("{values:#?}")), cx))
//! });
//! let username = form.input(field!(username), window, cx, |input| input.placeholder("shadcn"));
//! form.read(cx).field("username").label("Username").child(username)
//! ```

use std::{
    collections::{HashMap, HashSet},
    future::Future,
    pin::Pin,
    rc::Rc,
};

use gpui::{
    prelude::*, App, AsyncApp, ClickEvent, Context, Entity, Focusable, SharedString,
    Subscription, Task, Window,
};

use crate::ui::field::Field;
use crate::ui::input::{InputEvent, TextInput};

type Getter<T, V> = Rc<dyn Fn(&T) -> Option<&V>>;
type GetterMut<T, V> = Rc<dyn Fn(&mut T) -> Option<&mut V>>;
type ActionFuture = Pin<Box<dyn Future<Output = Result<(), ServerErrors>>>>;
type Action<T> = Rc<dyn Fn(T, AsyncApp) -> ActionFuture>;
type SuccessHandler<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

// Pinning the closures' signatures here is what lets them borrow from their argument.
fn getter<T, V>(get: impl Fn(&T) -> Option<&V> + 'static) -> Getter<T, V> {
    Rc::new(get)
}

fn getter_mut<T, V>(get: impl Fn(&mut T) -> Option<&mut V> + 'static) -> GetterMut<T, V> {
    Rc::new(get)
}

/// Names a field of `T` holding a `V`, like `"title"` or `"emails.2.address"`. Build one with
/// the [`field!`] macro rather than by hand.
pub struct FieldPath<T, V> {
    name: SharedString,
    get: Getter<T, V>,
    get_mut: GetterMut<T, V>,
}

impl<T, V> Clone for FieldPath<T, V> {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            get: self.get.clone(),
            get_mut: self.get_mut.clone(),
        }
    }
}

impl<T: 'static, V: 'static> FieldPath<T, V> {
    /// A path from its name and accessors; `field!(title)` writes this for you. The accessors
    /// are plain `fn`s so the macro's closures learn `T` from where the path is used.
    pub fn new(
        name: impl Into<SharedString>,
        get: fn(&T) -> Option<&V>,
        get_mut: fn(&mut T) -> Option<&mut V>,
    ) -> Self {
        Self {
            name: name.into(),
            get: getter(get),
            get_mut: getter_mut(get_mut),
        }
    }

    /// The dotted name errors are keyed by, such as `emails.2.address`.
    pub fn name(&self) -> &SharedString {
        &self.name
    }

    /// The value, or `None` when the path points past the end of an array.
    pub fn get<'a>(&self, values: &'a T) -> Option<&'a V> {
        (self.get)(values)
    }

    pub fn get_mut<'a>(&self, values: &'a mut T) -> Option<&'a mut V> {
        (self.get_mut)(values)
    }

    /// `outer.then(inner)` as a function, for the `field!` macro.
    pub fn join<W: 'static>(outer: Self, inner: FieldPath<V, W>) -> FieldPath<T, W> {
        outer.then(inner)
    }

    /// Continues into a field of the value, such as an array item's `address`.
    pub fn then<W: 'static>(&self, next: FieldPath<V, W>) -> FieldPath<T, W> {
        let (get, next_get) = (self.get.clone(), next.get.clone());
        let (get_mut, next_get_mut) = (self.get_mut.clone(), next.get_mut.clone());
        FieldPath {
            name: format!("{}.{}", self.name, next.name).into(),
            get: getter(move |values: &T| get(values).and_then(|value| next_get(value))),
            get_mut: getter_mut(move |values: &mut T| {
                get_mut(values).and_then(|value| next_get_mut(value))
            }),
        }
    }
}

impl<T: 'static, E: 'static> FieldPath<T, Vec<E>> {
    /// `array.at(index)` as a function, for the `field!` macro.
    pub fn index(array: Self, index: usize) -> FieldPath<T, E> {
        array.at(index)
    }

    /// The item at `index` of an array field.
    pub fn at(&self, index: usize) -> FieldPath<T, E> {
        let (get, get_mut) = (self.get.clone(), self.get_mut.clone());
        FieldPath {
            name: format!("{}.{index}", self.name).into(),
            get: getter(move |values: &T| get(values).and_then(|items| items.get(index))),
            get_mut: getter_mut(move |values: &mut T| {
                get_mut(values).and_then(|items| items.get_mut(index))
            }),
        }
    }
}

/// A [`FieldPath`] to a field of your values struct: `field!(title)`, `field!(address.city)`,
/// or `field!(emails[ix].address)` into an array item.
macro_rules! field {
    // Associated-function calls rather than `.at()` / `.then()`, so the value type flows in
    // from where the path is used and the closures below can name its fields.
    ($head:ident [$ix:expr] . $($rest:tt)+) => {
        $crate::ui::form::FieldPath::join(
            $crate::ui::form::FieldPath::index($crate::ui::form::field!($head), $ix),
            $crate::ui::form::field!($($rest)+),
        )
    };
    ($head:ident [$ix:expr]) => {
        $crate::ui::form::FieldPath::index($crate::ui::form::field!($head), $ix)
    };
    ($head:ident . $($rest:tt)+) => {
        $crate::ui::form::FieldPath::join($crate::ui::form::field!($head), $crate::ui::form::field!($($rest)+))
    };
    ($head:ident) => {
        $crate::ui::form::FieldPath::new(
            stringify!($head),
            |values| Some(&values.$head),
            |values| Some(&mut values.$head),
        )
    };
}
pub(crate) use field;

/// The rules for one value, each with the message shown when it fails. Start from
/// [`string`], [`number`], [`array`], [`boolean`] or [`optional`]; add your own with `refine`.
pub struct Check<V> {
    tests: Vec<(Box<dyn Fn(&V) -> bool>, SharedString)>,
}

impl<V: 'static> Check<V> {
    /// A check with no rules.
    pub fn new() -> Self {
        Self { tests: Vec::new() }
    }

    /// Passes when `test` returns true, like zod's `.refine`.
    pub fn refine(mut self, test: impl Fn(&V) -> bool + 'static, message: impl Into<SharedString>) -> Self {
        self.tests.push((Box::new(test), message.into()));
        self
    }

    /// The message of the first rule that fails. Like zod's resolver in react-hook-form, a field
    /// shows one error at a time.
    fn first_error(&self, value: &V) -> Option<SharedString> {
        self.tests
            .iter()
            .find(|(test, _)| !test(value))
            .map(|(_, message)| message.clone())
    }
}

impl<V: 'static> Default for Check<V> {
    fn default() -> Self {
        Self::new()
    }
}

/// Rules for a `String`.
pub fn string() -> Check<String> {
    Check::new()
}

impl Check<String> {
    /// At least `len` characters (not bytes, so "한글" is two).
    pub fn min(self, len: usize, message: impl Into<SharedString>) -> Self {
        self.refine(move |value| value.chars().count() >= len, message)
    }

    /// At most `len` characters.
    pub fn max(self, len: usize, message: impl Into<SharedString>) -> Self {
        self.refine(move |value| value.chars().count() <= len, message)
    }

    /// Not empty once surrounding whitespace is trimmed.
    pub fn required(self, message: impl Into<SharedString>) -> Self {
        self.refine(|value| !value.trim().is_empty(), message)
    }

    /// Shaped like an email address: one `@`, a dotted domain, no spaces.
    pub fn email(self, message: impl Into<SharedString>) -> Self {
        self.refine(|value| is_email(value), message)
    }
}

fn is_email(value: &str) -> bool {
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !value.chars().any(char::is_whitespace)
        && !domain.contains('@')
        && domain.split('.').count() >= 2
        && domain.split('.').all(|part| !part.is_empty())
}

/// Number types `number()` accepts.
pub trait Number: PartialOrd + Copy + 'static {}
impl Number for i32 {}
impl Number for i64 {}
impl Number for u32 {}
impl Number for u64 {}
impl Number for usize {}
impl Number for f32 {}
impl Number for f64 {}

/// Rules for a number.
pub fn number<N: Number>() -> Check<N> {
    Check::new()
}

impl<N: Number> Check<N> {
    /// At least `min`, inclusive.
    pub fn min(self, min: N, message: impl Into<SharedString>) -> Self {
        self.refine(move |value| *value >= min, message)
    }

    /// At most `max`, inclusive.
    pub fn max(self, max: N, message: impl Into<SharedString>) -> Self {
        self.refine(move |value| *value <= max, message)
    }
}

/// Rules for a `Vec`, such as how many items it may hold. Check each item with
/// [`Schema::each`].
pub fn array<E: 'static>() -> Check<Vec<E>> {
    Check::new()
}

impl<E: 'static> Check<Vec<E>> {
    /// At least `len` items.
    pub fn min(self, len: usize, message: impl Into<SharedString>) -> Self {
        self.refine(move |items| items.len() >= len, message)
    }

    /// At most `len` items.
    pub fn max(self, len: usize, message: impl Into<SharedString>) -> Self {
        self.refine(move |items| items.len() <= len, message)
    }
}

/// Rules for a `bool`, such as a switch that must be on.
pub fn boolean() -> Check<bool> {
    Check::new()
}

impl Check<bool> {
    /// Passes only when the value is `true`.
    pub fn accepted(self, message: impl Into<SharedString>) -> Self {
        self.refine(|value| *value, message)
    }
}

/// Rules for an `Option`, such as a select with nothing chosen yet.
pub fn optional<V: 'static>() -> Check<Option<V>> {
    Check::new()
}

impl<V: 'static> Check<Option<V>> {
    /// Passes once a value is set.
    pub fn required(self, message: impl Into<SharedString>) -> Self {
        self.refine(|value| value.is_some(), message)
    }
}

/// A validation failure: which field, and what to tell the user.
#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    pub path: SharedString,
    pub message: SharedString,
}

type Rule<T> = Box<dyn Fn(&T, &mut Vec<Issue>)>;

/// What makes a `T` valid, like a zod object schema. Rules run in the order you add them,
/// which is also the order "focus the first invalid field" follows.
pub struct Schema<T> {
    rules: Vec<Rule<T>>,
}

impl<T: 'static> Schema<T> {
    /// A schema that accepts everything.
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    /// Checks one field.
    pub fn field<V: 'static>(mut self, path: FieldPath<T, V>, check: Check<V>) -> Self {
        self.rules.push(Box::new(move |values, issues| {
            if let Some(message) = path.get(values).and_then(|value| check.first_error(value)) {
                issues.push(Issue {
                    path: path.name().clone(),
                    message,
                });
            }
        }));
        self
    }

    /// Checks a field of every array item; errors land on `emails.2.address`-style paths.
    pub fn each<E: 'static, V: 'static>(
        mut self,
        array: FieldPath<T, Vec<E>>,
        item: FieldPath<E, V>,
        check: Check<V>,
    ) -> Self {
        self.rules.push(Box::new(move |values, issues| {
            let Some(items) = array.get(values) else {
                return;
            };
            for (ix, entry) in items.iter().enumerate() {
                if let Some(message) = item.get(entry).and_then(|value| check.first_error(value)) {
                    issues.push(Issue {
                        path: format!("{}.{ix}.{}", array.name(), item.name()).into(),
                        message,
                    });
                }
            }
        }));
        self
    }

    /// A rule across fields, such as "passwords match", reported on `path`.
    pub fn refine(
        mut self,
        path: impl Into<SharedString>,
        test: impl Fn(&T) -> bool + 'static,
        message: impl Into<SharedString>,
    ) -> Self {
        let (path, message) = (path.into(), message.into());
        self.rules.push(Box::new(move |values, issues| {
            if !test(values) {
                issues.push(Issue {
                    path: path.clone(),
                    message: message.clone(),
                });
            }
        }));
        self
    }

    /// Every failure, at most one per field, in rule order.
    pub fn validate(&self, values: &T) -> Vec<Issue> {
        let mut issues = Vec::new();
        for rule in &self.rules {
            rule(values, &mut issues);
        }
        let mut seen = HashSet::new();
        issues.retain(|issue| seen.insert(issue.path.clone()));
        issues
    }
}

impl<T: 'static> Default for Schema<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// What a submit action reports back: errors for fields and/or one for the whole form.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerErrors {
    fields: Vec<Issue>,
    form: Option<SharedString>,
}

impl ServerErrors {
    pub fn new() -> Self {
        Self::default()
    }

    /// An error shown on one field, like "That name is taken."
    pub fn field(mut self, path: impl Into<SharedString>, message: impl Into<SharedString>) -> Self {
        self.fields.push(Issue {
            path: path.into(),
            message: message.into(),
        });
        self
    }

    /// An error about the submission as a whole, read back with [`Form::form_error`].
    pub fn form(mut self, message: impl Into<SharedString>) -> Self {
        self.form = Some(message.into());
        self
    }
}

/// When fields validate before the first submit, like react-hook-form's `mode`. After a
/// submit every mode revalidates on change, so errors clear as the user fixes them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Mode {
    /// Only on submit.
    #[default]
    OnSubmit,
    /// When a field loses focus.
    OnBlur,
    /// On every change.
    OnChange,
    /// On a field's first blur, then on every change.
    OnTouched,
    /// On blur and on change.
    All,
}

/// Where the last submit got to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SubmitState {
    /// Not submitted since the form was created or reset.
    #[default]
    Idle,
    /// The action is running.
    Pending,
    /// Valid, and the action (if any) succeeded.
    Succeeded,
    /// Invalid, or the action returned errors.
    Failed,
}

#[derive(Clone)]
struct Error {
    issue: Issue,
    /// Server errors stay until their own field changes; schema errors also clear once
    /// another field's change fixes them, like a "passwords match" rule.
    server: bool,
}

/// A text input the form owns and keeps in sync with one field.
struct Binding<T> {
    key: SharedString,
    path: FieldPath<T, String>,
    input: Entity<TextInput>,
    _subscriptions: [Subscription; 2],
}

/// Marks the binding keys of inputs inside array items.
const ITEM_KEY_PREFIX: &str = "#";

/// Item keys start here so they never collide with the `0..len` keys of an untouched array.
const FIRST_ITEM_KEY: u64 = 1 << 32;

/// A form over your values type `T`: its values and defaults, the schema, errors, touched
/// fields, submit count and the pending action. Create it once with `cx.new` (or
/// `window.use_keyed_state`) and render from `form.read(cx)`.
pub struct Form<T> {
    values: T,
    defaults: T,
    schema: Schema<T>,
    mode: Mode,
    errors: Vec<Error>,
    form_error: Option<SharedString>,
    touched: HashSet<SharedString>,
    submit_count: usize,
    state: SubmitState,
    bindings: Vec<Binding<T>>,
    item_keys: HashMap<SharedString, Vec<u64>>,
    next_item_key: u64,
    action: Option<Action<T>>,
    on_success: Option<SuccessHandler<T>>,
    /// Dropping the task cancels the action, which is how reset abandons one.
    task: Option<Task<()>>,
}

impl<T: Clone + PartialEq + 'static> Form<T> {
    /// A form starting at `defaults`, which `reset` returns to.
    pub fn new(defaults: T) -> Self {
        Self {
            values: defaults.clone(),
            defaults,
            schema: Schema::new(),
            mode: Mode::default(),
            errors: Vec::new(),
            form_error: None,
            touched: HashSet::new(),
            submit_count: 0,
            state: SubmitState::Idle,
            bindings: Vec::new(),
            item_keys: HashMap::new(),
            next_item_key: FIRST_ITEM_KEY,
            action: None,
            on_success: None,
            task: None,
        }
    }

    pub fn schema(mut self, schema: Schema<T>) -> Self {
        self.schema = schema;
        self
    }

    /// When fields validate before the first submit. See [`Mode`].
    pub fn mode(mut self, mode: Mode) -> Self {
        self.mode = mode;
        self
    }

    /// An async action that receives the valid values, like a server action. While it runs
    /// the form is pending and further submits are ignored; return `ServerErrors` to show
    /// errors on fields or on the form.
    pub fn action<F>(
        mut self,
        action: impl Fn(T, AsyncApp) -> F + 'static,
    ) -> Self
    where
        F: Future<Output = Result<(), ServerErrors>> + 'static,
    {
        self.action = Some(Rc::new(move |values, cx| Box::pin(action(values, cx))));
        self
    }

    /// Runs after a valid submit, once the action (if any) has succeeded.
    pub fn on_success(mut self, handler: impl Fn(&T, &mut Window, &mut App) + 'static) -> Self {
        self.on_success = Some(Rc::new(handler));
        self
    }

    pub fn values(&self) -> &T {
        &self.values
    }

    pub fn defaults(&self) -> &T {
        &self.defaults
    }

    /// The error shown on a field, such as `"title"` or `"emails.2.address"`.
    pub fn error(&self, name: &str) -> Option<SharedString> {
        self.errors
            .iter()
            .find(|error| error.issue.path.as_ref() == name)
            .map(|error| error.issue.message.clone())
    }

    /// Whether a field has an error; pass it to a control's `.invalid(...)`.
    pub fn invalid(&self, name: &str) -> bool {
        self.error(name).is_some()
    }

    /// Every error, schema errors in rule order.
    pub fn errors(&self) -> impl Iterator<Item = &Issue> {
        self.errors.iter().map(|error| &error.issue)
    }

    /// A `Field` for `name` that shows its error and turns its label destructive.
    pub fn field(&self, name: &str) -> Field {
        match self.error(name) {
            Some(error) => Field::new().error(error),
            None => Field::new(),
        }
    }

    /// The error an action reported for the whole form.
    pub fn form_error(&self) -> Option<SharedString> {
        self.form_error.clone()
    }

    pub fn current_mode(&self) -> Mode {
        self.mode
    }

    pub fn state(&self) -> SubmitState {
        self.state
    }

    /// Whether the action is running; disable the submit button and show a spinner.
    pub fn is_pending(&self) -> bool {
        self.state == SubmitState::Pending
    }

    pub fn submit_count(&self) -> usize {
        self.submit_count
    }

    /// Whether the values differ from the defaults.
    pub fn is_dirty(&self) -> bool {
        self.values != self.defaults
    }

    /// Whether one field differs from its default.
    pub fn dirty<V: PartialEq + 'static>(&self, path: &FieldPath<T, V>) -> bool {
        path.get(&self.values) != path.get(&self.defaults)
    }

    /// Whether a field has lost focus since the form was created or reset.
    pub fn touched(&self, name: &str) -> bool {
        self.touched.contains(name)
    }

    /// Stable keys for an array field's items, one per item, in order. Key each row's element
    /// ids and inputs by these so a row keeps its state when another is removed or moved.
    pub fn keys<E: 'static>(&self, path: &FieldPath<T, Vec<E>>) -> Vec<u64> {
        let len = path.get(&self.values).map_or(0, Vec::len);
        match self.item_keys.get(path.name()) {
            Some(keys) if keys.len() == len => keys.clone(),
            _ => (0..len as u64).collect(),
        }
    }

    /// Changes when fields validate, clearing errors and submit state.
    pub fn set_mode(&mut self, mode: Mode, cx: &mut Context<Self>) {
        self.mode = mode;
        self.errors.clear();
        self.touched.clear();
        self.submit_count = 0;
        self.state = SubmitState::Idle;
        self.sync_invalid(cx);
        cx.notify();
    }

    /// Sets a field, updating any bound input and validating as the mode says.
    pub fn set_value<V: PartialEq + 'static>(
        &mut self,
        path: &FieldPath<T, V>,
        value: V,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(slot) = path.get_mut(&mut self.values) else {
            return;
        };
        if *slot == value {
            return;
        }
        *slot = value;
        self.sync_inputs(window, cx);
        self.changed(path.name().clone(), cx);
    }

    /// Edits a field in place, for values like a list of checked ids.
    pub fn update_value<V: Clone + PartialEq + 'static>(
        &mut self,
        path: &FieldPath<T, V>,
        update: impl FnOnce(&mut V),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut value) = path.get(&self.values).cloned() else {
            return;
        };
        update(&mut value);
        self.set_value(path, value, window, cx);
    }

    /// Shows an error on a field until that field changes, like react-hook-form's `setError`.
    pub fn set_error(&mut self, name: impl Into<SharedString>, message: impl Into<SharedString>, cx: &mut Context<Self>) {
        let path = name.into();
        self.errors.retain(|error| error.issue.path != path);
        self.errors.push(Error {
            issue: Issue {
                path,
                message: message.into(),
            },
            server: true,
        });
        self.sync_invalid(cx);
        cx.notify();
    }

    /// Clears every field error and the form error.
    pub fn clear_errors(&mut self, cx: &mut Context<Self>) {
        self.errors.clear();
        self.form_error = None;
        self.sync_invalid(cx);
        cx.notify();
    }

    /// Validates everything; if it all passes, runs the action and then `on_success`. If not,
    /// focuses the first invalid field that has a bound input.
    pub fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A second click while the action runs would send it twice.
        if self.is_pending() {
            return;
        }
        self.submit_count += 1;
        self.form_error = None;
        self.errors = self
            .schema
            .validate(&self.values)
            .into_iter()
            .map(|issue| Error { issue, server: false })
            .collect();
        self.sync_invalid(cx);
        cx.notify();
        if !self.errors.is_empty() {
            self.state = SubmitState::Failed;
            self.focus_first_error(window, cx);
            return;
        }

        let values = self.values.clone();
        let Some(action) = self.action.clone() else {
            self.state = SubmitState::Succeeded;
            if let Some(on_success) = self.on_success.clone() {
                on_success(&values, window, cx);
            }
            return;
        };
        self.state = SubmitState::Pending;
        let pending = action(values.clone(), cx.to_async());
        self.task = Some(cx.spawn_in(window, async move |this, cx| {
            let result = pending.await;
            cx.update(|window, cx| {
                this.update(cx, |form, cx| form.finish(&values, result, window, cx)).ok();
            })
            .ok();
        }));
    }

    fn finish(&mut self, values: &T, result: Result<(), ServerErrors>, window: &mut Window, cx: &mut Context<Self>) {
        self.task = None;
        match result {
            Ok(()) => {
                self.state = SubmitState::Succeeded;
                if let Some(on_success) = self.on_success.clone() {
                    on_success(values, window, cx);
                }
            }
            Err(server) => {
                self.state = SubmitState::Failed;
                self.form_error = server.form;
                for issue in server.fields {
                    self.errors.retain(|error| error.issue.path != issue.path);
                    self.errors.push(Error { issue, server: true });
                }
                self.sync_invalid(cx);
                self.focus_first_error(window, cx);
            }
        }
        cx.notify();
    }

    /// Back to the defaults, with errors, touched fields and submit count cleared. A pending
    /// action is abandoned.
    pub fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.task = None;
        self.values = self.defaults.clone();
        self.errors.clear();
        self.form_error = None;
        self.touched.clear();
        self.submit_count = 0;
        self.state = SubmitState::Idle;
        self.item_keys.clear();
        // Array rows go back to the defaults' keys, so their inputs are made afresh.
        self.bindings.retain(|binding| !binding.key.starts_with(ITEM_KEY_PREFIX));
        self.sync_inputs(window, cx);
        self.sync_invalid(cx);
        cx.notify();
    }

    /// Adds an item to the end of an array field.
    pub fn append<E: 'static>(&mut self, path: &FieldPath<T, Vec<E>>, item: E, cx: &mut Context<Self>) {
        let mut keys = self.keys(path);
        let Some(items) = path.get_mut(&mut self.values) else {
            return;
        };
        items.push(item);
        keys.push(self.next_item_key);
        self.next_item_key += 1;
        self.item_keys.insert(path.name().clone(), keys);
        // Inputs stay with their rows by key, so their text needs no syncing; each picks up its
        // new index when it next renders.
        self.changed(path.name().clone(), cx);
    }

    /// Removes the item at `index` of an array field, with its input and errors.
    pub fn remove<E: 'static>(&mut self, path: &FieldPath<T, Vec<E>>, index: usize, cx: &mut Context<Self>) {
        let mut keys = self.keys(path);
        let Some(items) = path.get_mut(&mut self.values) else {
            return;
        };
        if index >= items.len() {
            return;
        }
        items.remove(index);
        keys.remove(index);
        self.item_keys.insert(path.name().clone(), keys);

        let row = format!("{}.{index}", path.name());
        self.bindings.retain(|binding| !is_within(binding.path.name(), &row));
        // Errors below the removed row move up with their rows.
        let prefix = format!("{}.", path.name());
        self.errors.retain(|error| !is_within(&error.issue.path, &row));
        for error in &mut self.errors {
            let Some(rest) = error.issue.path.strip_prefix(prefix.as_str()) else {
                continue;
            };
            let (ix, tail) = match rest.split_once('.') {
                Some((ix, tail)) => (ix, format!(".{tail}")),
                None => (rest, String::new()),
            };
            let Ok(old) = ix.parse::<usize>() else {
                continue;
            };
            if old > index {
                let moved = format!("{prefix}{}{tail}", old - 1);
                error.issue.path = moved.into();
            }
        }
        // Inputs stay with their rows by key, so their text needs no syncing; each picks up its
        // new index when it next renders.
        self.changed(path.name().clone(), cx);
    }

    /// Moves the item at `from` to `to` in an array field.
    pub fn move_item<E: 'static>(&mut self, path: &FieldPath<T, Vec<E>>, from: usize, to: usize, cx: &mut Context<Self>) {
        let mut keys = self.keys(path);
        let Some(items) = path.get_mut(&mut self.values) else {
            return;
        };
        if from >= items.len() || to >= items.len() || from == to {
            return;
        }
        let item = items.remove(from);
        items.insert(to, item);
        let key = keys.remove(from);
        keys.insert(to, key);
        self.item_keys.insert(path.name().clone(), keys);
        // Index-keyed errors no longer line up; recompute them below.
        let name = path.name().clone();
        let items = format!("{name}.");
        self.errors
            .retain(|error| error.server || !error.issue.path.starts_with(items.as_str()));
        self.changed(name, cx);
    }

    /// Binds a text input to a `String` field: typing sets the value, `set_value` and `reset`
    /// set the text, an error marks it invalid, blur counts as touched and Enter submits.
    /// Binding the same input again just updates its path, so it is safe to call every render.
    pub fn bind_input(
        &mut self,
        key: impl Into<SharedString>,
        path: FieldPath<T, String>,
        input: Entity<TextInput>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = key.into();
        if let Some(binding) = self.bindings.iter_mut().find(|binding| binding.key == key) {
            if binding.path.name() != path.name() {
                binding.path = path;
                self.sync_invalid(cx);
            }
            return;
        }
        let change_key = key.clone();
        let blur_key = key.clone();
        let subscriptions = [
            cx.subscribe_in(&input, window, move |form, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change(text) => form.input_changed(&change_key, text, cx),
                InputEvent::Submit(_) => form.submit(window, cx),
            }),
            cx.on_blur(&input.focus_handle(cx), window, move |form, _, cx| form.input_blurred(&blur_key, cx)),
        ];
        self.bindings.push(Binding {
            key,
            path,
            input,
            _subscriptions: subscriptions,
        });
        self.sync_inputs(window, cx);
        self.sync_invalid(cx);
    }

    fn input_changed(&mut self, key: &SharedString, text: &SharedString, cx: &mut Context<Self>) {
        let Some(path) = self.binding(key).map(|binding| binding.path.clone()) else {
            return;
        };
        let Some(slot) = path.get_mut(&mut self.values) else {
            return;
        };
        // `set_text` from a reset echoes back here with the value already in place.
        if slot.as_str() == text.as_ref() {
            return;
        }
        *slot = text.to_string();
        self.changed(path.name().clone(), cx);
    }

    fn input_blurred(&mut self, key: &SharedString, cx: &mut Context<Self>) {
        let Some(name) = self.binding(key).map(|binding| binding.path.name().clone()) else {
            return;
        };
        self.touched.insert(name.clone());
        if matches!(self.mode, Mode::OnBlur | Mode::OnTouched | Mode::All) {
            self.revalidate(&name);
            self.sync_invalid(cx);
            cx.notify();
        }
    }

    fn binding(&self, key: &SharedString) -> Option<&Binding<T>> {
        self.bindings.iter().find(|binding| &binding.key == key)
    }

    fn changed(&mut self, name: SharedString, cx: &mut Context<Self>) {
        let validate = self.submit_count > 0
            || matches!(self.mode, Mode::OnChange | Mode::All)
            || (self.mode == Mode::OnTouched && self.touched.contains(&name));
        // An error the server put on this field is about the old value.
        self.errors
            .retain(|error| !(error.server && is_within(&error.issue.path, &name)));
        if validate {
            self.revalidate(&name);
        }
        self.sync_invalid(cx);
        cx.notify();
    }

    /// Runs the whole schema, like zod's resolver, but only shows new errors for `name` (and
    /// the fields under it), so untouched fields stay quiet. Errors elsewhere that are now
    /// fixed still clear.
    fn revalidate(&mut self, name: &str) {
        let issues = self.schema.validate(&self.values);
        self.errors.retain(|error| {
            if is_within(&error.issue.path, name) {
                return false;
            }
            error.server || issues.iter().any(|issue| issue.path == error.issue.path)
        });
        for issue in issues {
            if is_within(&issue.path, name) {
                self.errors.push(Error { issue, server: false });
            }
        }
    }

    fn focus_first_error(&self, window: &mut Window, cx: &mut App) {
        let first = self.errors.iter().find_map(|error| {
            self.bindings
                .iter()
                .find(|binding| binding.path.name() == &error.issue.path)
        });
        if let Some(binding) = first {
            let handle = binding.input.focus_handle(cx);
            window.focus(&handle, cx);
        }
    }

    fn sync_inputs(&self, window: &mut Window, cx: &mut App) {
        for binding in &self.bindings {
            let Some(value) = binding.path.get(&self.values) else {
                continue;
            };
            if binding.input.read(cx).text().as_ref() != value.as_str() {
                let value = value.clone();
                binding.input.update(cx, |input, cx| input.set_text(value, window, cx));
            }
        }
    }

    fn sync_invalid(&self, cx: &mut App) {
        for binding in &self.bindings {
            let invalid = self.invalid(binding.path.name());
            binding.input.update(cx, |input, cx| input.set_invalid(invalid, cx));
        }
    }
}

/// `path` is `name` itself or a field inside it: `emails.2.address` is within `emails`.
fn is_within(path: &str, name: &str) -> bool {
    let name = name.trim_end_matches('.');
    path == name || path.strip_prefix(name).is_some_and(|rest| rest.starts_with('.'))
}

/// One-line wiring for controls, called on the form entity from a render function.
pub trait FormExt<T> {
    /// A text input bound to `path`, created by `build` the first time and owned by the form.
    fn input(
        &self,
        path: FieldPath<T, String>,
        window: &mut Window,
        cx: &mut App,
        build: impl FnOnce(TextInput) -> TextInput,
    ) -> Entity<TextInput>;

    /// Like `input`, for a field inside an array item: keyed by the item's stable key from
    /// [`Form::keys`] so the row keeps its input when others are removed.
    fn item_input(
        &self,
        item_key: u64,
        path: FieldPath<T, String>,
        window: &mut Window,
        cx: &mut App,
        build: impl FnOnce(TextInput) -> TextInput,
    ) -> Entity<TextInput>;

    /// A handler that sets `path` to the control's new value: a checkbox's or switch's
    /// `on_toggle`, a select's `on_change` for a `SharedString` field.
    fn on_change<V: Clone + PartialEq + 'static>(
        &self,
        path: FieldPath<T, V>,
    ) -> impl Fn(&V, &mut Window, &mut App) + 'static;

    /// A handler that edits `path` from what the control reports, such as a radio index
    /// mapped to a plan id, or adding a checked id to a list.
    fn on_change_with<V: Clone + PartialEq + 'static, A: 'static>(
        &self,
        path: FieldPath<T, V>,
        update: impl Fn(&mut V, &A) + 'static,
    ) -> impl Fn(&A, &mut Window, &mut App) + 'static;

    /// A submit button's `on_click`.
    fn handle_submit(&self) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static;

    /// A reset button's `on_click`.
    fn handle_reset(&self) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static;
}

impl<T: Clone + PartialEq + 'static> FormExt<T> for Entity<Form<T>> {
    fn input(
        &self,
        path: FieldPath<T, String>,
        window: &mut Window,
        cx: &mut App,
        build: impl FnOnce(TextInput) -> TextInput,
    ) -> Entity<TextInput> {
        let key = path.name().clone();
        bound_input(self, key, path, window, cx, build)
    }

    fn item_input(
        &self,
        item_key: u64,
        path: FieldPath<T, String>,
        window: &mut Window,
        cx: &mut App,
        build: impl FnOnce(TextInput) -> TextInput,
    ) -> Entity<TextInput> {
        // The row key plus the field's own name, which doesn't shift with the row's index.
        let leaf = path.name().rsplit('.').next().unwrap_or_default().to_string();
        bound_input(self, format!("{ITEM_KEY_PREFIX}{item_key}.{leaf}").into(), path, window, cx, build)
    }

    fn on_change<V: Clone + PartialEq + 'static>(
        &self,
        path: FieldPath<T, V>,
    ) -> impl Fn(&V, &mut Window, &mut App) + 'static {
        self.on_change_with(path, |value: &mut V, new: &V| *value = new.clone())
    }

    fn on_change_with<V: Clone + PartialEq + 'static, A: 'static>(
        &self,
        path: FieldPath<T, V>,
        update: impl Fn(&mut V, &A) + 'static,
    ) -> impl Fn(&A, &mut Window, &mut App) + 'static {
        let form = self.downgrade();
        move |event, window, cx| {
            form.update(cx, |form, cx| {
                form.update_value(&path, |value| update(value, event), window, cx)
            })
            .ok();
        }
    }

    fn handle_submit(&self) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let form = self.downgrade();
        move |_, window, cx| {
            form.update(cx, |form, cx| form.submit(window, cx)).ok();
        }
    }

    fn handle_reset(&self) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let form = self.downgrade();
        move |_, window, cx| {
            form.update(cx, |form, cx| form.reset(window, cx)).ok();
        }
    }
}

fn bound_input<T: Clone + PartialEq + 'static>(
    form: &Entity<Form<T>>,
    key: SharedString,
    path: FieldPath<T, String>,
    window: &mut Window,
    cx: &mut App,
    build: impl FnOnce(TextInput) -> TextInput,
) -> Entity<TextInput> {
    if let Some(binding) = form.read(cx).binding(&key) {
        let (input, stale) = (binding.input.clone(), binding.path.name() != path.name());
        if stale {
            form.update(cx, |form, cx| form.bind_input(key, path, input.clone(), window, cx));
        }
        return input;
    }
    let text = path.get(form.read(cx).values()).cloned().unwrap_or_default();
    let input = cx.new(|cx| build(TextInput::new(cx)).default_value(text));
    form.update(cx, |form, cx| form.bind_input(key, path, input.clone(), window, cx));
    input
}
