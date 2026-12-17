/**
 * What can be concluded from one practice session's own evidence: the
 * selected lesson's goal and situation, the learner turns that were
 * recorded, and any hint that was offered before a turn. Feedback cites
 * the learner's own transcribed sentence, explains why a fix helps in
 * that situation or why a phrasing sounds more natural, and proposes a
 * next practice step. It never scores pronunciation.
 *
 * Trust rules are the point of this module. Speech recognition returns
 * text only — there is no confidence signal on the transcript — so a
 * quote matching the transcript does not by itself prove the recognizer
 * heard correctly. A turn is dropped from evidence when:
 * - a controlled speech sample is available and does not match the
 *   transcript (the sample and the transcript disagree);
 * - the transcript is a recognizer hallucination marker for non-speech
 *   audio (bracketed notes such as "[ Inaudible ]");
 * - the transcript is the app's own prompt text echoed back, in
 *   whole or as a contiguous part the microphone caught (playback),
 *   i.e. the app's words, not the learner's;
 * - nothing was recognized, or the capture carried no audible signal.
 * Dropped turns are reported as limits, never as learner mistakes.
 * When too little trustworthy evidence remains, the assessment says so
 * instead of inferring progress.
 *
 * Per goal element the conclusion is one of: "unaided" (the learner
 * produced it without supplied wording), "hinted" (the learner reused
 * wording a hint or the prompt supplied), "tried" (the learner had a
 * conversational opportunity and spoke to the topic, but the element
 * is not there yet), or "no-opportunity" (nothing in the session
 * invited or attempted it). Those four are deliberately different
 * conclusions: a hinted success is not unaided mastery, and having no
 * chance to try is not the same as trying and not getting there yet.
 */

export interface SessionTurnInput {
  /** Recognized transcript of what the learner said in this turn. */
  learner: string;
  /** What the app said immediately before this turn (opening line or follow-up). */
  prompt: string;
  /** Wording supplied as a hint before this turn, when any was offered. */
  hint?: string;
  /**
   * The words actually spoken, for controlled comparison samples only.
   * In the live app this is never available, which is itself a limit:
   * cross-checking is then impossible and the assessment says so.
   */
  spoken?: string;
  /** Peak capture amplitude of the turn, when the capture stage reported it. */
  peakAmplitude?: number;
}

export interface SessionEvidenceInput {
  lessonId: string;
  situation: string;
  goal: string;
  turns: readonly SessionTurnInput[];
}

export type ElementStatus =
  | "unaided"
  | "hinted"
  | "tried"
  | "no-opportunity"
  | "insufficient-evidence";

export type DroppedReason =
  | "stt-mismatch"
  | "hallucination-marker"
  | "app-text-echo"
  | "empty-transcript"
  | "no-audible-signal";

export interface DroppedTurn {
  /** 1-based position of the turn in the session. */
  turn: number;
  reason: DroppedReason;
}

export interface ElementConclusion {
  id: string;
  label: string;
  status: ElementStatus;
  /** Exact substring of the learner transcript this conclusion rests on. */
  quote?: string;
  why?: string;
  nextStep?: string;
}

export type FeedbackKind = "strength" | "hinted-progress" | "improve" | "naturalness";

export interface FeedbackItem {
  kind: FeedbackKind;
  elementId?: string;
  /** 1-based position of the turn the quote comes from. */
  turn: number;
  quote: string;
  why: string;
  nextStep: string;
}

export interface SessionAssessment {
  lessonId: string;
  situation: string;
  goal: string;
  /** False when too little trustworthy evidence remains to conclude anything. */
  sufficient: boolean;
  elements: ElementConclusion[];
  feedback: FeedbackItem[];
  nextSteps: string[];
  limits: string[];
  droppedTurns: DroppedTurn[];
}

interface GoalElementDef {
  id: string;
  label: string;
  /** The observable element in a learner transcript. */
  present: RegExp;
  /** A conversational prompt that invites this element. */
  opportunity: RegExp;
  /** Learner words showing the topic was attempted without the element. */
  topic: RegExp;
  presentWhy: (quote: string, situation: string) => string;
  hintedWhy: (quote: string, situation: string) => string;
  absentWhy: (situation: string) => string;
  presentNext: string;
  hintedNext: string;
  absentNext: string;
}

const NAME_PATTERN = /\b(?:my name is|i am|i'm)\s+[a-z][a-z'-]*/i;
const LIKE_PATTERN = /\bi\s+(?:like|love|enjoy|prefer)\b[^.]*|\bmy hobby is\b[^.]*|\bi spend\b[^.]*time\b[^.]*/i;
const REASON_PATTERN = /\bbecause\s+[^.]+/i;
const ORDER_PATTERN =
  /\b(?:i'?d like|i would like|can i have|could i have|i'?ll have)\s+[^.,;]+|\b(?:i want|give me)\s+[^.,;]+/i;
const SPECIFIC_PATTERN =
  /\b(?:large|small|medium|big|hot|cold|iced|fresh|cheese|chicken|orange|with|without)\b[^.]*|\b(?:a|an)\s+(?:large|small|medium|big)\s+\w+/i;
const GOING_TO_PATTERN = /\bgoing to\s+[a-z]+[^.]*/i;
const TIME_PLACE_PATTERN =
  /\b(?:saturday|sunday|monday|tuesday|wednesday|thursday|friday|tomorrow|tonight|this weekend|in the morning|in the afternoon|in the evening|at\s+\S+|with\s+\w+|to the\s+\w+)\b[^.]*|\b(?:park|beach|home|office|school|gym|market|cafe|party)\b[^.]*/i;

const TOPIC_LIKE =
  /\b(?:like|love|enjoy|play|read|watch|listen|music|football|hiking|cook|draw|swim|dance|travel|games?|movies?|books?)\w*/i;
const TOPIC_ORDER =
  /\b(?:coffee|tea|sandwich|juice|cake|milk|water|order|drink|hungry|thirsty|breakfast|lunch)\w*/i;
const TOPIC_WEEKEND = /\b(?:weekend|plan|tomorrow|going|will|visit|meet|travel|party)\w*/i;

const WHY_CUE = /\bwhy\b/i;

function reasonDef(): GoalElementDef {
  return {
    id: "reason",
    label: "Một lý do ngắn",
    present: REASON_PATTERN,
    opportunity: WHY_CUE,
    topic: /\b(?:love|enjoy|fun|relaxing|happy|tasty|delicious|hungry|thirsty|tired)\b/i,
    presentWhy: (quote, situation) =>
      `Bạn cho lý do ngay trong câu “${quote}”, nên người nghe hiểu vì sao bạn chọn như vậy — đúng điều mục tiêu của bài cần trong tình huống này: ${situation}`,
    hintedWhy: (quote, situation) =>
      `Bạn dùng được khung câu có lý do “${quote}” với sự hỗ trợ của gợi ý. Đây là bước khởi đầu tốt trong tình huống này: ${situation}`,
    absentWhy: (situation) =>
      `Mục tiêu của bài cần một lý do ngắn nêu bằng cấu trúc bài đang luyện (“because …”) vì trong tình huống này (${situation}) người nghe mới biết lựa chọn của bạn dựa trên điều gì; thêm “because …” vào câu giúp câu trả lời trọn mục tiêu và rõ lý do chọn lựa.`,
    presentNext:
      "Thử nói lại câu của bạn với một lý do mới, vẫn bắt đầu bằng “because”, để câu tự nhiên và đầy đủ hơn.",
    hintedNext:
      "Thử nói lại cùng ý mà không nhìn gợi ý: tự nghĩ một lý do mới và bắt đầu bằng “because”.",
    absentNext:
      "Luyện một câu có “because”: nói lại điều bạn vừa nói rồi thêm “because …” bằng một lý do thật của bạn.",
  };
}

const LESSON_ELEMENTS: Record<string, readonly GoalElementDef[]> = {
  "club-introduction": [
    {
      id: "name",
      label: "Tự giới thiệu tên",
      present: NAME_PATTERN,
      opportunity: /\b(?:your name|who are you|introduce yourself|tell me about yourself)\b/i,
      topic: /\b(?:name|call me|i am|i'm|this is)\b/i,
      presentWhy: (quote, situation) =>
        `Bạn giới thiệu được tên trong câu “${quote}”, giúp đối phương xưng hô đúng khi làm quen — điều tình huống cần ngay từ đầu: ${situation}`,
      hintedWhy: (quote, situation) =>
        `Bạn nói được câu giới thiệu tên “${quote}” với sự hỗ trợ của gợi ý; trong buổi làm quen như thế này, tên là phần mở đầu người nghe cần trước tiên: ${situation}`,
      absentWhy: (situation) =>
        `Buổi làm quen này (${situation}) thường bắt đầu bằng việc cho đối phương biết tên bạn bằng mẫu bài đang luyện (“My name is …”); nói tên trong mẫu đó giúp người nghe xưng hô đúng ngay từ đầu.`,
      presentNext:
        "Thử giới thiệu lại bằng cả tên và một hoạt động bạn thích trong một câu liền mạch.",
      hintedNext:
        "Thử tự giới thiệu tên lần nữa mà không dựa vào gợi ý, chỉ cần “My name is …” rồi tiếp tục câu của bạn.",
      absentNext:
        "Luyện câu mở đầu ngắn: “Hi, I'm …” hoặc “My name is …”, kèm một hoạt động bạn thích.",
    },
    {
      id: "liked-activity",
      label: "Một hoạt động bạn thích",
      present: LIKE_PATTERN,
      opportunity: /\b(?:like to do|free time|hobbies?|enjoy|interests?)\b/i,
      topic: TOPIC_LIKE,
      presentWhy: (quote, situation) =>
        `Câu “${quote}” nêu rõ hoạt động bạn thích, đúng điều câu mở đầu hỏi trong tình huống này: ${situation}`,
      hintedWhy: (quote, situation) =>
        `Bạn dùng được khung câu có gợi ý trong câu “${quote}” để nói hoạt động mình thích; đó là cách bắt đầu hợp lý trong tình huống này: ${situation}`,
      absentWhy: (situation) =>
        `Câu mở đầu hỏi bạn thích làm gì lúc rảnh, và tình huống này (${situation}) cần bạn nêu hoạt động mình thích bằng mẫu bài đang luyện (“I like …ing …”) để cuộc trò chuyện đi tiếp; nói rõ hoạt động kèm mẫu đó giúp người nghe bắt đúng ý và hỏi tiếp được.`,
      presentNext:
        "Thử thêm một chi tiết nhỏ về hoạt động đó, ví dụ khi nào bạn thường làm việc đó hoặc với ai.",
      hintedNext:
        "Thử nói lại hoạt động bạn thích bằng lời của bạn, không chép khung câu gợi ý.",
      absentNext:
        "Luyện mẫu “I like …ing …”: chọn một hoạt động thật của bạn rồi nói thành một câu hoàn chỉnh.",
    },
    reasonDef(),
  ],
  "cafe-order": [
    {
      id: "order",
      label: "Gọi một món cụ thể",
      present: ORDER_PATTERN,
      opportunity: /\b(?:what can i get|what would you like|would you like|order|get for you)\b/i,
      topic: TOPIC_ORDER,
      presentWhy: (quote, situation) =>
        `Câu “${quote}” gọi rõ món bạn muốn ngay tại quầy, đúng điều tình huống cần: ${situation}`,
      hintedWhy: (quote, situation) =>
        `Bạn gọi món bằng khung câu gợi ý trong câu “${quote}”; tại quầy như thế này, nói rõ món cần gọi là bước chính: ${situation}`,
      absentWhy: (situation) =>
        `Ở quầy (${situation}), người bán cần biết đúng món bạn gọi bằng mẫu bài đang luyện (“I'd like …”); gọi món trong mẫu đó giúp quầy làm đúng món và khỏi phải hỏi lại.`,
      presentNext: "Thử gọi lại món đó kèm kích cỡ hoặc cách dùng bạn muốn nêu thêm.",
      hintedNext: "Thử gọi món lần nữa mà không nhìn gợi ý, dùng lời của bạn cho món bạn thật sự muốn.",
      absentNext:
        "Luyện câu gọi món “I'd like a …, please.” với một món bạn thật sự muốn gọi.",
    },
    {
      id: "specific-item",
      label: "Chi tiết cho món cụ thể hơn",
      present: SPECIFIC_PATTERN,
      opportunity: /\b(?:size|large|small|exactly|which one|anything else)\b/i,
      topic: TOPIC_ORDER,
      presentWhy: (quote, situation) =>
        `Chi tiết trong câu “${quote}” giúp người bán làm đúng món bạn muốn trong tình huống này: ${situation}`,
      hintedWhy: (quote, situation) =>
        `Bạn nêu được chi tiết món với sự hỗ trợ của gợi ý trong câu “${quote}”; chi tiết này giúp quầy làm đúng ý bạn trong tình huống: ${situation}`,
      absentWhy: (situation) =>
        `Mục tiêu của bài là gọi món cụ thể; trong tình huống này (${situation}) thêm một chi tiết như kích cỡ hay cách dùng giúp người bán khỏi phải hỏi lại và câu nghe trọn vẹn hơn.`,
      presentNext: "Thử thêm một chi tiết nữa cho món, ví dụ kích cỡ hoặc “with …”.",
      hintedNext: "Thử tự thêm chi tiết cho món mà không dựa vào gợi ý đã cho.",
      absentNext:
        "Luyện thêm một chi tiết vào câu gọi món: kích cỡ (“large/small”) hoặc “with …”.",
    },
    reasonDef(),
  ],
  "weekend-plans": [
    {
      id: "going-to-plan",
      label: "Kế hoạch với “going to”",
      present: GOING_TO_PATTERN,
      opportunity: /\b(?:going to do|plans?|this weekend)\b/i,
      topic: TOPIC_WEEKEND,
      presentWhy: (quote, situation) =>
        `Câu “${quote}” nói kế hoạch bằng “going to”, đúng cấu trúc mục tiêu của bài cần cho tình huống này: ${situation}`,
      hintedWhy: (quote, situation) =>
        `Bạn dùng được “going to” với sự hỗ trợ của gợi ý trong câu “${quote}”; đây là cấu trúc chính của bài trong tình huống này: ${situation}`,
      absentWhy: (situation) =>
        `Mục tiêu của bài là nói kế hoạch bằng “going to”; trong tình huống này (${situation}) dùng “going to + động từ” giúp người nghe hiểu ngay đó là việc bạn dự định làm.`,
      presentNext: "Thử nói thêm một kế hoạch thứ hai cũng bằng “going to”.",
      hintedNext: "Thử nói lại kế hoạch của bạn bằng “going to” mà không dựa vào khung câu gợi ý.",
      absentNext:
        "Luyện mẫu “I'm going to …”: chọn một việc cuối tuần thật rồi nói “going to” kèm động từ đó.",
    },
    {
      id: "time-or-place",
      label: "Thời gian hoặc địa điểm rõ ràng",
      present: TIME_PLACE_PATTERN,
      opportunity: /\b(?:when|where|what time|who with)\b/i,
      topic: TOPIC_WEEKEND,
      presentWhy: (quote, situation) =>
        `Câu “${quote}” cho thời gian hoặc địa điểm rõ ràng, nên kế hoạch nghe cụ thể và dễ theo dõi trong tình huống này: ${situation}`,
      hintedWhy: (quote, situation) =>
        `Bạn thêm được thời gian/địa điểm với sự hỗ trợ của gợi ý trong câu “${quote}”; chi tiết này làm kế hoạch cụ thể hơn trong tình huống: ${situation}`,
      absentWhy: (situation) =>
        `Kế hoạch chỉ trọn vẹn khi người nghe biết khi nào hoặc ở đâu; trong tình huống này (${situation}) hãy nói thêm thời gian hoặc địa điểm bằng một cụm rõ ràng như “on Saturday” hay “at the park” để kế hoạch nghe cụ thể và dễ theo dõi.`,
      presentNext: "Thử thêm cả thời gian và địa điểm cho cùng một kế hoạch.",
      hintedNext: "Thử tự thêm thời gian hoặc địa điểm mà không nhìn gợi ý.",
      absentNext:
        "Luyện thêm “on Saturday”, “in the morning” hoặc “at the park” vào câu kế hoạch của bạn.",
    },
  ],
};

const HALLUCINATION_MARKERS = [
  "[inaudible]",
  "[background noise]",
  "[background speech]",
  "[foreign language]",
  "[music]",
  "[blank audio]",
  "[silence]",
  "[noise]",
];

const EXPANSIONS: Record<string, string> = {
  "i'd": "i would",
  "i'll": "i will",
  "i'm": "i am",
  "don't": "do not",
  "can't": "can not",
  "won't": "will not",
  "it's": "it is",
  "that's": "that is",
  "what's": "what is",
  "i've": "i have",
};

/** Lowercase, punctuation-free, contraction-expanded word sequence for comparisons. */
export function normalizeSpeechText(text: string): string {
  const lowered = text.toLowerCase().replace(/[’‘]/g, "'");
  const withoutPunctuation = lowered.replace(/[^a-z0-9\s']/g, " ");
  return withoutPunctuation
    .split(/\s+/)
    .filter((word) => word !== "")
    .map((word) => EXPANSIONS[word] ?? word)
    .join(" ")
    .replace(/\s+/g, " ")
    .trim();
}

interface TrustedTurn extends SessionTurnInput {
  index: number; // 0-based position in the session input
}

function dropReasonFor(turn: SessionTurnInput): DroppedReason | null {
  const normalized = normalizeSpeechText(turn.learner);
  if (normalized === "") {
    return "empty-transcript";
  }
  const lowered = turn.learner.toLowerCase();
  if (
    HALLUCINATION_MARKERS.some((marker) => lowered.includes(marker)) ||
    /^\s*\[[^\]]+\]\s*$/.test(turn.learner.trim())
  ) {
    return "hallucination-marker";
  }
  if (turn.peakAmplitude !== undefined && turn.peakAmplitude <= 0) {
    return "no-audible-signal";
  }
  const promptNormalized = normalizeSpeechText(turn.prompt);
  // A transcript that is entirely a contiguous slice of the prompt is
  // indistinguishable from the microphone catching part of playback,
  // however short — drop it as evidence rather than credit it. A
  // single word is exempt: one-word answers are ordinary replies.
  const learnerWordCount = normalized.split(" ").length;
  if (
    promptNormalized !== "" &&
    ((learnerWordCount >= 2 &&
      containsSequence(promptNormalized, normalized)) ||
      (normalized.length >= 20 && promptNormalized.includes(normalized)))
  ) {
    return "app-text-echo";
  }
  if (
    turn.spoken !== undefined &&
    normalizeSpeechText(turn.spoken) !== normalized
  ) {
    return "stt-mismatch";
  }
  return null;
}

const DROP_LIMITS: Record<DroppedReason, string> = {
  "stt-mismatch":
    "bản transcript không khớp mẫu lời đã nói đối chiếu nên lượt này bị bỏ qua, không dùng để nhận xét người học",
  "hallucination-marker":
    "transcript là dấu hiệu máy nhận diện cho đoạn không có lời nói rõ ràng nên lượt này bị bỏ qua",
  "app-text-echo":
    "transcript trùng lời của ứng dụng (mic thu lại tiếng phát) nên lượt này không phải bằng chứng về người học",
  "empty-transcript": "không nhận diện được lời nói trong lượt này",
  "no-audible-signal": "đoạn thu không có tín hiệu nghe được nên lượt này bị bỏ qua",
};

function quotedSpans(text: string): string[] {
  const spans: string[] = [];
  const pattern = /["“‘]([^"”’]{3,})["”’]/g;
  let match: RegExpExecArray | null;
  while ((match = pattern.exec(text)) !== null) {
    spans.push(match[1]);
  }
  return spans;
}

function containsSequence(haystack: string, needle: string): boolean {
  return needle !== "" && ` ${haystack} `.includes(` ${needle} `);
}

/**
 * True when the wording the learner reused was supplied before the turn:
 * a hint whose words mostly reappear in the turn, a quoted example in the
 * prompt that the learner repeated, or the prompt itself containing the
 * exact phrasing the learner produced.
 */
function turnWasHinted(turn: SessionTurnInput, matchedQuote: string): boolean {
  const learnerNorm = normalizeSpeechText(turn.learner);
  const matchNorm = normalizeSpeechText(matchedQuote);
  if (turn.hint !== undefined && turn.hint.trim() !== "") {
    if (containsSequence(normalizeSpeechText(turn.hint), matchNorm)) {
      return true;
    }
    const hintWords = normalizeSpeechText(turn.hint)
      .split(" ")
      .filter((word) => word.length >= 3);
    if (hintWords.length > 0) {
      const learnerWords = new Set(learnerNorm.split(" "));
      const reused = hintWords.filter((word) => learnerWords.has(word)).length;
      if (reused / hintWords.length >= 0.6) {
        return true;
      }
    }
  }
  for (const span of quotedSpans(turn.prompt)) {
    if (containsSequence(learnerNorm, normalizeSpeechText(span))) {
      return true;
    }
  }
  return (
    matchNorm.split(" ").length >= 3 &&
    containsSequence(normalizeSpeechText(turn.prompt), matchNorm)
  );
}

function firstSentenceWith(text: string, pattern: RegExp): string | undefined {
  const sentences = text
    .split(/(?<=[.!?])\s+/)
    .map((sentence) => sentence.trim())
    .filter((sentence) => sentence !== "");
  return (
    sentences.find((sentence) => pattern.test(sentence)) ?? sentences[0]
  );
}

interface EvidenceHit {
  turn: TrustedTurn;
  quote: string;
  hinted: boolean;
}

function presentEvidence(
  def: GoalElementDef,
  turns: readonly TrustedTurn[],
): EvidenceHit | null {
  const hits: EvidenceHit[] = [];
  for (const turn of turns) {
    def.present.lastIndex = 0;
    const match = def.present.exec(turn.learner);
    if (match !== null) {
      const quote = match[0].trim();
      // A quote is only ever emitted when it is a verbatim substring of
      // the learner's own transcript for this session.
      if (quote !== "" && turn.learner.includes(quote)) {
        hits.push({ turn, quote, hinted: turnWasHinted(turn, quote) });
      }
    }
  }
  return hits.find((hit) => !hit.hinted) ?? hits[0] ?? null;
}

function triedTurn(
  def: GoalElementDef,
  turns: readonly TrustedTurn[],
): { turn: TrustedTurn; quote: string } | null {
  for (const turn of turns) {
    def.opportunity.lastIndex = 0;
    def.topic.lastIndex = 0;
    if (def.opportunity.test(turn.prompt) || def.topic.test(turn.learner)) {
      const quote = firstSentenceWith(turn.learner, def.topic);
      if (quote !== undefined && turn.learner.includes(quote)) {
        return { turn, quote };
      }
    }
  }
  return null;
}

interface NaturalnessRule {
  /** Only the lesson whose situation this phrasing belongs to. */
  lessonId: string;
  /** Must be an element id of that lesson; never emitted elsewhere. */
  elementId: string;
  pattern: RegExp;
  suggest: (match: RegExpExecArray) => string;
  why: string;
  nextStep: string;
}

const NATURALNESS_RULES: readonly NaturalnessRule[] = [
  {
    lessonId: "cafe-order",
    elementId: "order",
    pattern: /\bi want\s+([^.,;]+)/i,
    suggest: (match) => `I'd like ${match[1].trim()}, please`,
    why: "Khi gọi món, “I'd like …, please” lịch sự và tự nhiên hơn “I want …”, vì đây là cách người bản xứ thường dùng ở quầy khi nhờ làm một món.",
    nextStep: "Thử gọi lại món vừa rồi bằng “I'd like …, please.”",
  },
];

/**
 * Goal element ids a lesson assesses, in definition order. Lessons
 * absent from the assessment definitions assess no element here, so
 * they practice none of the catalog's observed elements either.
 */
export function goalElementIdsForLesson(lessonId: string): readonly string[] {
  return (LESSON_ELEMENTS[lessonId] ?? []).map((def) => def.id);
}

/**
 * Assesses one session against its lesson goal using only the session's
 * own turns. Pure and synchronous: no playback, no persistence, no
 * model call, so the result cannot invent evidence that is not in the
 * input. The end-of-session presentation consumes this result later.
 */
export function assessSession(input: SessionEvidenceInput): SessionAssessment {
  const limits: string[] = [];
  const droppedTurns: DroppedTurn[] = [];
  const trusted: TrustedTurn[] = [];
  let sawSpokenSample = false;

  input.turns.forEach((turn, index) => {
    if (turn.spoken !== undefined) {
      sawSpokenSample = true;
    }
    const reason = dropReasonFor(turn);
    if (reason !== null) {
      droppedTurns.push({ turn: index + 1, reason });
    } else {
      trusted.push({ ...turn, index });
    }
  });

  for (const dropped of droppedTurns) {
    limits.push(`Lượt ${dropped.turn} không dùng làm bằng chứng: ${DROP_LIMITS[dropped.reason]}.`);
  }
  if (!sawSpokenSample && trusted.length > 0) {
    limits.push(
      "Transcript là kết quả nhận diện giọng nói tự động và ứng dụng không có tín hiệu độ tin cậy cho từng lượt; một trích dẫn khớp transcript chưa tự chứng minh máy đã nghe đúng lời đã nói, nên các nhận xét chỉ dựa trên nội dung transcript và không chấm phát âm.",
    );
  }
  if (sawSpokenSample) {
    limits.push(
      "Các lượt có mẫu lời nói đối chiếu chỉ được dùng khi mẫu và transcript khớp nhau; lượt không khớp bị bỏ qua thay vì dùng để nhận xét người học.",
    );
  }

  const defs = LESSON_ELEMENTS[input.lessonId];
  if (defs === undefined) {
    limits.push(
      "Bài luyện này chưa có tiêu chí quan sát được xác định trước nên chưa thể kết luận được mục tiêu đạt hay chưa từ buổi nói này.",
    );
    return {
      lessonId: input.lessonId,
      situation: input.situation,
      goal: input.goal,
      sufficient: false,
      elements: [],
      feedback: [],
      nextSteps: [
        "Hãy nói thử một lượt rõ ràng gần mic để lần đánh giá sau có bằng chứng đáng tin.",
      ],
      limits,
      droppedTurns,
    };
  }

  if (trusted.length === 0) {
    limits.push(
      "Chưa có lượt nói đáng tin nào trong buổi nên chưa thể kết luận điều gì về mục tiêu; thiếu bằng chứng không phải lỗi của người học.",
    );
    return {
      lessonId: input.lessonId,
      situation: input.situation,
      goal: input.goal,
      sufficient: false,
      elements: defs.map((def) => ({
        id: def.id,
        label: def.label,
        status: "insufficient-evidence" as ElementStatus,
      })),
      feedback: [],
      nextSteps: [
        "Giữ nút, nói một câu tiếng Anh gần mic thật rõ rồi thả nút để thử lại; khi có lượt đáng tin, buổi sẽ được đánh giá dựa trên chính các câu đó.",
      ],
      limits,
      droppedTurns,
    };
  }

  const elements: ElementConclusion[] = [];
  const feedback: FeedbackItem[] = [];
  const nextSteps: string[] = [];
  const addNextStep = (step: string) => {
    if (!nextSteps.includes(step)) {
      nextSteps.push(step);
    }
  };

  for (const def of defs) {
    const present = presentEvidence(def, trusted);
    if (present !== null) {
      const hinted = present.hinted;
      elements.push({
        id: def.id,
        label: def.label,
        status: hinted ? "hinted" : "unaided",
        quote: present.quote,
        why: hinted
          ? def.hintedWhy(present.quote, input.situation)
          : def.presentWhy(present.quote, input.situation),
        nextStep: hinted ? def.hintedNext : def.presentNext,
      });
      feedback.push({
        kind: hinted ? "hinted-progress" : "strength",
        elementId: def.id,
        turn: present.turn.index + 1,
        quote: present.quote,
        why: hinted
          ? def.hintedWhy(present.quote, input.situation)
          : def.presentWhy(present.quote, input.situation),
        nextStep: hinted ? def.hintedNext : def.presentNext,
      });
      addNextStep(hinted ? def.hintedNext : def.presentNext);
      continue;
    }
    const tried = triedTurn(def, trusted);
    if (tried !== null) {
      elements.push({
        id: def.id,
        label: def.label,
        status: "tried",
        quote: tried.quote,
        why: def.absentWhy(input.situation),
        nextStep: def.absentNext,
      });
      feedback.push({
        kind: "improve",
        elementId: def.id,
        turn: tried.turn.index + 1,
        quote: tried.quote,
        why: def.absentWhy(input.situation),
        nextStep: def.absentNext,
      });
      addNextStep(def.absentNext);
      continue;
    }
    elements.push({
      id: def.id,
      label: def.label,
      status: "no-opportunity",
      why: `Trong các lượt đã ghi nhận của buổi, chưa thấy lượt nào được nhận diện là mời hoặc thử phần “${def.label}”, nên chưa thể kết luận phần này đạt hay chưa.`,
      nextStep: def.absentNext,
    });
    addNextStep(def.absentNext);
  }

  for (const rule of NATURALNESS_RULES) {
    if (rule.lessonId !== input.lessonId) {
      continue;
    }
    if (!defs.some((def) => def.id === rule.elementId)) {
      continue;
    }
    for (const turn of trusted) {
      rule.pattern.lastIndex = 0;
      const match = rule.pattern.exec(turn.learner);
      if (match !== null) {
        const quote = match[0].trim();
        if (quote !== "" && turn.learner.includes(quote)) {
          feedback.push({
            kind: "naturalness",
            elementId: rule.elementId,
            turn: turn.index + 1,
            quote,
            why: `${rule.why} Câu của bạn là “${quote}”; tự nhiên hơn là “${rule.suggest(match)}”.`,
            nextStep: rule.nextStep,
          });
          addNextStep(rule.nextStep);
        }
        break;
      }
    }
  }

  return {
    lessonId: input.lessonId,
    situation: input.situation,
    goal: input.goal,
    sufficient: true,
    elements,
    feedback,
    nextSteps,
    limits,
    droppedTurns,
  };
}
