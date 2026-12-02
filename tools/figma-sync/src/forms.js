// The form demos from registry/examples/form, each drawn in the state its demo shows. A demo that
// validates gets a "State=Error" variant showing the errors from its schema after a failed submit.

const FORMS = (() => {
  // base-nova pieces, as registry/ui draws them: 32px controls with `rounded-lg`, no shadows.
  const KIND = {
    default: { fill: "primary", c: "primary_foreground" },
    outline: { fill: "background", c: "foreground", stroke: "border" },
    ghost: { c: "foreground" },
  };
  const btn = (label, kind = "default", o = {}) => {
    const k = KIND[kind];
    const h = o.sm ? 28 : 32;
    const kids = [];
    if (o.icon) kids.push(icon(o.icon, o.sm ? 14 : 16, o.iconC || k.c));
    if (label != null) kids.push(text(label, { s: o.sm ? 13 : 14, wt: "Medium", c: k.c }));
    return row({ name: `Button / ${label ?? o.icon}`, h, w: label == null ? h : undefined, p: label == null ? 0 : [0, 10], gap: 6, r: "radius", fill: k.fill, stroke: k.stroke, justify: "center", opacity: o.disabled ? 0.5 : undefined }, kids);
  };
  const input = (value, o = {}) => row({ name: "Input", h: 32, w: o.w ?? "fill", p: [0, o.pr ?? 10, 0, 10], gap: 6, r: "radius", stroke: o.invalid ? "destructive" : o.focus ? "ring" : "input" }, [
    text(value || o.placeholder || "", { s: 14, c: value ? "foreground" : "muted_foreground", grow: true }),
    ...(o.trail || []),
  ]);
  const textarea = (placeholder, o = {}) => col({ name: "Textarea", w: "fill", h: 116, p: [8, 10], r: "radius", stroke: o.invalid ? "destructive" : "input" }, [text(placeholder, { s: 14, c: "muted_foreground" })]);
  const select = (value, o = {}) => row({ name: "Select", h: 32, w: o.w ?? "fill", p: [0, 8, 0, 10], gap: 6, r: "radius", stroke: o.invalid ? "destructive" : "input", justify: "between" }, [
    text(value || o.placeholder, { s: 14, c: value ? "foreground" : "muted_foreground" }), icon("CHEVRON_DOWN", 16, "muted_foreground")]);
  const cb = (checked, invalid) => row({ name: "Checkbox", w: 16, h: 16, r: 4, fill: checked ? "primary" : null, stroke: invalid ? "destructive" : checked ? "primary" : "input", justify: "center" },
    checked ? [icon("CHECK", 14, "primary_foreground")] : []);
  const check = (label, o = {}) => row({ gap: 8, align: o.desc ? "start" : "center", w: o.desc ? "fill" : undefined, opacity: o.disabled ? 0.5 : undefined }, [
    cb(o.checked, o.invalid),
    o.desc ? col({ gap: 4, grow: true }, [text(label, { s: 14, wt: "Medium", c: o.invalid ? "destructive" : "foreground" }), text(o.desc, { s: 14, c: "muted_foreground", w: "fill" })])
      : text(label, { s: 14, wt: "Medium", c: o.invalid ? "destructive" : "foreground" })]);
  const radio = (on, invalid) => on
    ? row({ name: "Radio", w: 16, h: 16, r: "radius-full", fill: "primary", justify: "center" }, [dot(6, "primary_foreground")])
    : dot(16, null, { stroke: invalid ? "destructive" : "input", name: "Radio" });
  const radioCard = (title, desc, on, invalid) => row({ name: `Choice / ${title}`, w: "fill", p: 10, gap: 8, align: "start", r: "radius", stroke: on ? "primary" : "border", strokeO: on ? 0.3 : undefined, fill: on ? "primary" : null, fillO: on ? 0.05 : undefined }, [
    col({ gap: 0, grow: true }, [text(title, { s: 14, wt: "Medium", c: invalid ? "destructive" : "foreground" }), text(desc, { s: 14, c: "muted_foreground", lh: 21, w: "fill" })]),
    radio(on, invalid)]);
  const toggle = (on, label, o = {}) => {
    const s = box("N", { name: "Switch", w: o.sm ? 24 : 32, h: o.sm ? 14 : 18, r: "radius-full", fill: on ? "primary" : "input" });
    const d = o.sm ? 12 : 16;
    const k = dot(d, "background"); s.appendChild(k); k.x = on ? (o.sm ? 11 : 15) : 1; k.y = 1;
    return label ? row({ gap: 8 }, [s, text(label, { s: 14, wt: "Medium" })]) : s;
  };
  const error = (msg) => text(msg, { s: 14, c: "destructive", w: "fill", lh: 20 });
  const errors = (msgs) => col({ name: "Errors", w: "fill", gap: 4 }, msgs.map((m) => row({ w: "fill", gap: 8, align: "start" }, [
    row({ w: 8, h: 20, p: [8, 0, 0, 4] }, [dot(4, "destructive")]), text(m, { s: 14, c: "destructive", grow: true, lh: 20 })])));
  /** A Field: label, control, help text, error. */
  const field = (label, control, o = {}) => col({ name: `Field / ${label}`, w: "fill", gap: 8 }, [
    label ? text(label, { s: 14, wt: "Medium", c: o.error ? "destructive" : "foreground" }) : null,
    control,
    o.desc ? text(o.desc, { s: 14, c: "muted_foreground", w: "fill", lh: 21 }) : null,
    o.error ? (Array.isArray(o.error) ? errors(o.error) : error(o.error)) : null,
  ].filter(Boolean));
  /** A horizontal Field: label and help text, then the control. */
  const hfield = (label, desc, control, o = {}) => row({ name: `Field / ${label}`, w: "fill", gap: 8, align: "start" }, [
    col({ grow: true, gap: 2 }, [text(label, { s: 14, wt: "Medium", c: o.error ? "destructive" : "foreground" }), text(desc, { s: 14, c: "muted_foreground", w: "fill", lh: 21 }), o.error ? error(o.error) : null].filter(Boolean)),
    control]);
  const fieldset = (legend, desc, kids, o = {}) => col({ name: `FieldSet / ${legend}`, w: "fill", gap: 16 }, [
    col({ w: "fill", gap: 0 }, [text(legend, { s: o.small ? 14 : 16, wt: "Medium", lh: o.small ? 20 : 24 }), desc ? text(desc, { s: 14, c: "muted_foreground", w: "fill", lh: 21 }) : null].filter(Boolean)),
    ...kids]);
  /** A nova Card: header, content and a muted footer bar. */
  const card = (title, desc, body, footer, w = 448) => col({ name: "Card", w, gap: 16, p: [16, 0, 0, 0], fill: "card", stroke: "foreground", strokeO: 0.1, r: "radius-card", clip: true }, [
    col({ name: "Header", w: "fill", p: [0, 16], gap: 4 }, [text(title, { s: 16, wt: "Medium" }), text(desc, { s: 14, c: "muted_foreground", w: "fill" })]),
    col({ name: "Content", w: "fill", p: [0, 16] }, [body]),
    row({ name: "Footer", w: "fill", p: 16, gap: 8, fill: "muted", fillO: 0.5, stroke: "border", sides: "t" }, footer),
  ]);
  const stack = (gap, kids) => col({ w: "fill", gap }, kids.filter(Boolean));
  const sep = () => hr();
  const resetSave = (save = "Save") => [btn("Reset", "outline"), btn(save)];
  /** Default and Error variants from one builder taking `err`. */
  const states = (build) => ({ "State=Default": () => build(false), "State=Error": () => build(true) });

  return [
    { name: "Input", file: "input", desc: "A text input bound to a String field; the form marks it invalid when the field has an error.",
      variants: states((err) => card("Profile Settings", "Update your profile information below.",
        field("Username", input(err ? "ab" : "", { placeholder: "shadcn", invalid: err }), {
          desc: "This is your public display name. Must be between 3 and 10 characters. Must only contain letters, numbers, and underscores.",
          error: err && "Username must be at least 3 characters." }),
        resetSave())) },

    { name: "Textarea", file: "textarea", desc: "A multi-line input binds the same way; Enter adds a newline instead of submitting.",
      variants: states((err) => card("Personalization", "Customize your experience by telling us more about yourself.",
        field("More about you", textarea("I'm a software engineer...", { invalid: err }), {
          desc: "Tell us more about yourself. This will be used to help us personalize your experience.",
          error: err && "Please provide at least 10 characters." }),
        resetSave())) },

    { name: "Select", file: "select", desc: "A select reads its value from the form and reports changes with on_change_with.",
      variants: states((err) => card("Language Preferences", "Select your preferred spoken language.",
        hfield("Spoken Language", "For best results, select the language you speak.", select(null, { placeholder: "Select", w: 120, invalid: err }),
          { error: err && "Please select your spoken language." }),
        resetSave(), 512)) },

    { name: "Checkbox", file: "checkbox", desc: "A group of checkboxes edits one Vec field, and array().min requires at least one.",
      variants: states((err) => card("Notifications", "Manage your notification preferences.",
        stack(24, [
          fieldset("Responses", "Get notified for requests that take time, like research or image generation.", [check("Push notifications", { checked: true, disabled: true })], { small: true }),
          sep(),
          fieldset("Tasks", "Get notified when tasks you've created have updates.", [
            stack(12, [check("Push notifications", { invalid: err }), check("Email notifications", { invalid: err })]),
            err ? error("Please select at least one notification type.") : null,
          ].filter(Boolean), { small: true }),
        ]),
        resetSave())) },

    { name: "Radio Group", file: "radio_group", desc: "Radio cards store the chosen plan's id in the field.",
      variants: states((err) => card("Subscription Plan", "See pricing and features for each plan.",
        fieldset("Plan", "You can upgrade or downgrade your plan at any time.", [
          stack(12, [
            radioCard("Starter (100K tokens/month)", "For everyday use with basic features.", false, err),
            radioCard("Pro (1M tokens/month)", "For advanced AI usage with more features.", false, err),
            radioCard("Enterprise (Unlimited tokens)", "For large teams and heavy usage.", false, err)]),
          err ? error("You must select a subscription plan to continue.") : null,
        ].filter(Boolean)),
        resetSave())) },

    { name: "Switch", file: "switch", desc: "A switch hands its value straight to a bool field; boolean().accepted requires it on.",
      variants: states((err) => card("Security Settings", "Manage your account security preferences.",
        hfield("Multi-factor authentication", "Enable multi-factor authentication to secure your account.", toggle(false),
          { error: err && "It is highly recommended to enable two-factor authentication." }),
        resetSave())) },

    { name: "Complex Forms", file: "complex", desc: "Radio cards, a select, a checkbox list and a switch in one form, validated by one schema.",
      variants: states((err) => card("You're almost there!", "Choose your subscription plan and billing period.",
        stack(24, [
          fieldset("Subscription Plan", "Choose your subscription plan.", [stack(12, [
            radioCard("Basic", "For individuals and small teams", true),
            radioCard("Pro", "For businesses with higher demands", false)])]),
          sep(),
          field("Billing Period", select(null, { placeholder: "Select", invalid: err }), { desc: "Choose how often you want to be billed.", error: err && "Please select a billing period." }),
          sep(),
          fieldset("Add-ons", "Select additional features you'd like to include.", [
            stack(16, [
              check("Analytics", { desc: "Advanced analytics and reporting", invalid: err }),
              check("Backup", { desc: "Automated daily backups", invalid: err }),
              check("Priority Support", { desc: "24/7 premium customer support", invalid: err })]),
            err ? error("Please select at least one add-on") : null,
          ].filter(Boolean)),
          sep(),
          hfield("Email Notifications", "Receive email updates about your subscription", toggle(false)),
        ]),
        [btn("Save Preferences"), btn("Reset", "outline")])) },

    { name: "Array Fields", file: "array", desc: "Rows of a Vec field you can append, insert, move and remove; each row validates on its own.",
      variants: states((err) => {
        const rowFor = (ix, value, invalid) => field(null, input(value, {
          placeholder: "name@example.com", invalid, pr: 4,
          trail: [row({ gap: 0 }, [ix > 0 ? btn(null, "ghost", { icon: "ARROW_UP", sm: true, iconC: "muted_foreground" }) : null, btn(null, "ghost", { icon: "X", sm: true, iconC: "muted_foreground" })].filter(Boolean))],
        }), { error: invalid && "Enter a valid email address." });
        return card("Contact Emails", "Manage your contact email addresses.",
          fieldset("Email Addresses", "Add up to 5 email addresses where we can contact you.", [
            stack(16, [rowFor(0, err ? "ada@example.com" : ""), rowFor(1, err ? "grace@" : "", err)]),
            row({ gap: 8 }, [btn("Add Email Address", "outline", { sm: true }), btn("Insert at Top", "ghost", { sm: true })]),
          ]),
          resetSave());
      }) },

    { name: "Actions", file: "actions", desc: "An async action runs after validation passes and can return errors for a field or the whole form.",
      variants: states((err) => card("Create project", "Deploy your new project in one click.",
        stack(24, [
          err ? row({ name: "Alert", w: "fill", p: [10, 12], gap: 10, align: "start", r: "radius", stroke: "border", fill: "card" }, [
            icon("CIRCLE_ALERT", 16, "destructive"),
            col({ gap: 2, grow: true }, [text("Couldn't create the project", { s: 14, wt: "Medium", c: "destructive" }), text("EU West is at capacity right now. Pick another region.", { s: 14, c: "destructive", o: 0.9, w: "fill" })])]) : null,
          field("Name", input(err ? "acme-web" : "", { placeholder: "acme-web" }), { desc: "Lowercase letters, numbers and dashes." }),
          field("Region", select(err ? "EU West (Ireland)" : "US East (Virginia)")),
        ]),
        resetSave("Create project"))) },

    { name: "Validation Modes", file: "modes", desc: "Pick a mode, then type in a field and leave it to see when its error appears.",
      variants: states((err) => col({ w: 448, gap: 24 }, [
        stack(8, [
          row({ name: "Tabs", h: 32, p: 3, gap: 0, r: "radius", fill: "muted" }, ["OnSubmit", "OnBlur", "OnChange", "OnTouched", "All"].map((m, i) =>
            row({ h: 26, p: [0, 6], r: "radius-md", fill: i === 0 ? "background" : null, stroke: i === 0 ? "border" : null, justify: "center" }, [text(m, { s: 14, wt: "Medium", c: i === 0 ? "foreground" : "muted_foreground" })]))),
          text("Validation triggers on submit (default).", { s: 14, c: "muted_foreground" }),
        ]),
        field("Email", input(err ? "ada@" : "", { placeholder: "name@example.com", invalid: err }), { error: err && "Enter a valid email address." }),
        field("Username", input(err ? "ad" : "", { placeholder: "shadcn", invalid: err }), { error: err && "Username must be at least 3 characters." }),
        field("Plan", select(null, { placeholder: "Select a plan", invalid: err }), { error: err && "Pick a plan." }),
        row({ gap: 8 }, [btn("Reset", "outline"), btn("Submit"), row({ p: [0, 0, 0, 8] }, [text(err ? "Submitted 1 times. Touched: email, username." : "Submitted 0 times. Touched: none.", { s: 14, c: "muted_foreground" })])]),
      ])) },

    { name: "Set Focus", file: "set_focus", desc: "set_focus moves focus to any bound control; a failed submit focuses the first invalid field.",
      variants: states((err) => card("Invite a teammate", "Focus any field from code, whatever kind of control it is.",
        stack(20, [
          stack(8, [
            row({ w: "fill", wrap: true, gap: 8, rowGap: 8 }, ["Role", "Contact", "Name", "Code", "Terms", "Digest"].map((l) => btn(l, "outline", { sm: true }))),
            text(err ? "Focused: role" : "Focused: nothing", { s: 12, c: "muted_foreground" }),
          ]),
          field("Role", select(null, { placeholder: "Select a role", invalid: err }), { error: err && "Pick a role." }),
          field("Contact method", row({ gap: 24 }, ["Email", "Phone"].map((l) => row({ gap: 8 }, [radio(false, err), text(l, { s: 14, wt: "Medium", c: err ? "destructive" : "foreground" })]))), { error: err && "Pick how to reach them." }),
          field("Name", input("", { placeholder: "Ada Lovelace", invalid: err }), { error: err && "Enter their name." }),
          field("Invite code", row({ gap: 8 }, [0, 1].map(() => row({ gap: 0 }, [0, 1, 2].map((i) =>
            row({ w: 32, h: 32, stroke: err ? "destructive" : "input", sides: i === 0 ? "tlrb" : "trb", justify: "center" }, []))))), { error: err && "Enter the 6-digit invite code." }),
          field(null, check("Accept the terms of service", { invalid: err }), { error: err && "They must accept the terms." }),
          toggle(false, "Send a weekly digest"),
        ]),
        resetSave("Send invite"))) },

    { name: "Async Validation", file: "async_validation", desc: "A username checked by a simulated server once its rules pass, and a password that lists every rule it fails.",
      variants: states((err) => card("Create an account", "Pick a username and a password.",
        stack(24, [
          field("Username", input(err ? "admin" : "", { placeholder: "ada_l", invalid: err }), { error: err && "\"admin\" is already taken." }),
          field("Password", input(err ? "•••" : "", { placeholder: "••••••••", invalid: err }), { error: err && ["At least 8 characters.", "At least one number.", "At least one capital letter."] }),
        ]),
        resetSave("Create account"))) },

    { name: "Form State", file: "state", desc: "Everything react-hook-form's formState holds, live: dirty and touched fields, validity and submit state.", build: () => {
      const rows = [["isDirty", "false"], ["dirtyFields", "[]"], ["touchedFields", "[]"], ["isValid", "false"], ["isValidating", "false"], ["isSubmitted", "false"],
        ["isSubmitSuccessful", "false"], ["submitCount", "0"], ["isLoading", "false"], ["disabled", "false"], ["watch(email)", "\"\""], ["last change", "none"]];
      return row({ w: 672, gap: 16, align: "start" }, [
        card("Account", "Edit, blur and submit to watch the state change.",
          stack(20, [field("Email", input("", { placeholder: "m@example.com" })), field("Username", input("", { placeholder: "shadcn" }))]),
          [btn("Save")], 320),
        col({ name: "formState", grow: true, p: 16, gap: 16, r: "radius", stroke: "border" }, [
          text("formState", { s: 14, wt: "Medium" }),
          col({ w: "fill", gap: 4 }, rows.map(([k, v]) => row({ w: "fill", justify: "between", gap: 16 }, [text(k, { s: 12, mono: true, c: "muted_foreground" }), text(v, { s: 12, mono: true })]))),
          row({ w: "fill", wrap: true, gap: 8, rowGap: 8 }, [
            ...["Load profile", "Reset", "Reset, keep values", "Reset, keep errors"].map((l) => btn(l, "outline", { sm: true })),
            toggle(false, "Disable form", { sm: true })]),
        ]),
      ]);
    } },

    { name: "Array Row Controls", file: "array_controls", desc: "A select on every row of an array field; a failed submit focuses the row that needs a role.",
      variants: states((err) => {
        const member = (name, role, invalid) => stack(8, [
          row({ w: "fill", gap: 8 }, [col({ grow: true }, [input(name, { placeholder: "Name" })]), select(role, { placeholder: "Role", w: 128, invalid }), btn(null, "ghost", { icon: "X", iconC: "muted_foreground" })]),
          invalid ? text("Pick a role.", { s: 14, c: "destructive" }) : null]);
        return card("Team", "Everyone on the team needs a role.",
          stack(16, [member("Ada Lovelace", "Admin"), member("Grace Hopper", null, err), row({ gap: 0 }, [btn("Add Member", "outline", { sm: true })])]),
          resetSave(), 480);
      }) },
  ];
})();
