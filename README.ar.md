<div dir="rtl">

<p align="center"><img src="static/favicon.svg" width="64" alt=""></p>

<h1 align="center">Tokenfair</h1>

<p align="center"><b>بوابة ذكاء اصطناعي صغيرة تستضيفها بنفسك، تجمع واجهات النماذج المجانية وتعطي كل مستخدم في تطبيقك حصة يومية عادلة.</b><br>
ملف تنفيذي واحد بلغة Rust (نحو 5 ميغابايت)، متوافق مع OpenAI، ولا يرسل أي بيانات تتبع.</p>

<p align="center"><a href="README.md">English</a></p>

---

## لماذا

الخطط المجانية (Groq وGemini وCloudflare Workers AI وOpenRouter وOllama المحلي) سخية مجتمعة لكنها صغيرة كل واحدة على حدة،
ومستخدم واحد كثير الاستهلاك قد ينهي حصة اليوم على الجميع. يقف Tokenfair أمامها و:

- **يجمع المزودين المجانيين.** إذا نفدت حصة مزود أو تعطل، ينتقل الطلب إلى التالي دون أن يرى المستخدم خطأ.
- **يوزع بعدل.** لكل مستخدم مسجل (Supabase) ولكل زائر غير مسجل وللتطبيق كله حدود يومية خاصة.
- **يتكلم لغة المستخدم.** رسائل انتهاء الحصة بالعربية أو الإنجليزية أو الفرنسية، مع الوقت المتبقي حتى التجديد.
  والأسئلة المكتوبة بالعربية تذهب إلى مسار `arabic` لترسلها إلى النماذج الأفضل في العربية.
- **يعمل من المتصفح.** مفتاح المتصفح لا يعمل إلا على المواقع التي تحددها، فيمكن وضعه بأمان في تطبيق Lovable أو Bolt.
- **ينبهك مبكرًا.** رسالة على Telegram عندما يقترب مزود من حده اليومي.
- **خفيف.** ملف واحد، ذاكرة قليلة، وملف JSON للعدادات. بلا قاعدة بيانات وبلا تتبع.

## التشغيل السريع (Docker مع HTTPS)

<div dir="ltr">

```sh
git clone https://github.com/FirasMzoughi/tokenfair && cd tokenfair
./install.sh
```

</div>

السكربت ينشئ ملف `.env` بمفاتيح جديدة ثم يشغل docker compose. بعدها ضع مفتاح مزود مجاني واحدًا على الأقل في `.env`
(مثل `GROQ_API_KEY`) ثم شغّل `docker compose up -d`. ضع نطاقك في `TOKENFAIR_DOMAIN` ووجّه DNS إلى الخادم، وسيحصل Caddy على شهادة HTTPS تلقائيًا.

## التشغيل دون Docker

<div dir="ltr">

```sh
cargo build --release
cp tokenfair.example.toml tokenfair.toml
./target/release/tokenfair check
./target/release/tokenfair
```

</div>

## الاستعمال

**في صفحة ويب (Lovable أو Bolt أو HTML عادي):**

<div dir="ltr">

```html
<script src="https://ai.example.com/sdk.js" data-key="tf_pk_..."></script>
<script>
  const reply = await tokenfair.chat("مرحبا!");
</script>
```

</div>

إذا كان المستخدم مسجلًا عبر Supabase، ترسل المكتبة جلسته تلقائيًا فيحصل كل مستخدم على حصته.
الأمر الجاهز للصقه في Lovable وBolt موجود في [docs/lovable-prompt.md](docs/lovable-prompt.md).

**من الخادم (أي مكتبة OpenAI):** اجعل `baseURL` عنوان بوابتك متبوعًا بـ `/v1`، واستعمل مفتاح الخادم `tf_sk_...`،
وأرسل معرف المستخدم في الترويسة `X-Tokenfair-User`.

## الصفحات

- `/` الصفحة الرئيسية مع حالة المزودين مباشرة ومقاطع جاهزة للنسخ
- `/playground` محادثة تجريبية بمفتاحك
- `/admin` الاستهلاك لكل مزود وأكثر المستخدمين (تحتاج `admin_key`)
- `/v1/chat/completions` و`/v1/models` واجهة متوافقة مع OpenAI

كل الصفحات مدمجة في الملف التنفيذي، وتعمل على الهاتف واللوحي والحاسوب، بالعربية (من اليمين لليسار) والإنجليزية، وبالوضعين الفاتح والداكن.

### صفحات جديدة

التوثيق (`/docs`)، وصفحة Lovable وBolt (`/lovable`)، وأدلة مفاتيح API المجانية خطوة بخطوة (`/keys` ثم Groq وGemini وCloudflare وOpenRouter وMistral وOllama، والحدود مفحوصة يوم 14 ديسمبر 2026)، والمزودون، والاستضافة الذاتية على خادم Oracle المجاني، والأسئلة الشائعة، وسجل التغييرات، وصفحة الحالة (`/status`)، والخصوصية، وعن المشروع.

الموقع بعشرين لغة، والإنجليزية هي الافتراضية، وتُحمَّل كل لغة عند اختيارها فقط. الأدلة نفسها بالإنجليزية والعربية. الترجمات الثماني عشرة الأخرى آلية وتحتاج مراجعة من متحدث أصلي قبل الإطلاق.

## الإعداد

كل شيء في ملف TOML واحد، انظر [tokenfair.example.toml](tokenfair.example.toml). العدادات تتجدد يوميًا عند منتصف الليل بتوقيت UTC وتُحفظ في `state_file`.

## المساهمة

انظر [CONTRIBUTING.md](CONTRIBUTING.md)، والمهام الأولى السهلة في [docs/good-first-issues.md](docs/good-first-issues.md).

## الرخصة

MIT، انظر [LICENSE](LICENSE). اسم Tokenfair وشعاره ليسا مشمولين بالرخصة.

</div>
