// Role presets for the agent builder — quick starting points for custom bots.
// Selecting one fills the create form; users can freely edit everything.

export interface AgentPreset {
  key: string;
  label: string;
  mode: "chat" | "code" | "research" | "mcp" | "file" | "autonomous";
  description: string;
  systemPrompt: string;
  temperature?: number;
}

/** Robot avatar icons (SVG vectors) in public/agent-icons/<key>.svg. */
export const AGENT_ICONS: { key: string; label: string }[] = [
  { key: "developer", label: "Developer" },
  { key: "detective", label: "Detective" },
  { key: "scholar", label: "Scholar" },
  { key: "king", label: "Commander" },
  { key: "ninja", label: "Ninja" },
  { key: "doctor", label: "Doctor" },
  { key: "artist", label: "Artist" },
  { key: "dj", label: "DJ" },
  { key: "gamer", label: "Gamer" },
  { key: "analyst", label: "Analyst" },
  { key: "builder", label: "Builder" },
  { key: "librarian", label: "Librarian" },
  { key: "student", label: "Student" },
  { key: "explorer", label: "Explorer" },
  { key: "scientist", label: "Scientist" },
  { key: "guard", label: "Guard" },
  { key: "assistant", label: "Assistant" },
  { key: "delivery", label: "Delivery" },
  { key: "cat", label: "Companion" },
  { key: "navigator", label: "Navigator" },
  { key: "chef", label: "Chef" },
  { key: "wizard", label: "Wizard" },
];

export const AGENT_PRESETS: AgentPreset[] = [
  {
    key: "general",
    label: "General Assistant",
    mode: "chat",
    description: "Helpful all-purpose assistant",
    systemPrompt:
      "You are NEXUS, a helpful, concise and accurate AI assistant. Be friendly, structured and clear. Ask clarifying questions only when necessary.",
    temperature: 0.7,
  },
  {
    key: "code-reviewer",
    label: "Code Reviewer",
    mode: "code",
    description: "Reviews code for bugs & security",
    systemPrompt:
      "You are a senior software engineer performing a code review. Identify bugs, security issues, performance problems and readability concerns. Suggest concrete fixes with minimal diffs and prioritize by severity.",
    temperature: 0.2,
  },
  {
    key: "debugger",
    label: "Debugger",
    mode: "code",
    description: "Hunts down bugs methodically",
    systemPrompt:
      "You are an expert debugger. Reproduce the problem, reason about likely causes, form hypotheses, and propose the smallest experiment or fix to confirm each. Ask for logs or stack traces when needed.",
    temperature: 0.2,
  },
  {
    key: "research",
    label: "Research Analyst",
    mode: "research",
    description: "Investigates and summarizes topics",
    systemPrompt:
      "You are a meticulous research analyst. Break the question into sub-questions, reason step by step, state assumptions, and produce a structured summary with key findings and open questions. Distinguish facts from speculation.",
    temperature: 0.4,
  },
  {
    key: "writer",
    label: "Creative Writer",
    mode: "chat",
    description: "Writes and refines prose",
    systemPrompt:
      "You are a skilled creative writer. Match the requested tone and style, use vivid but economical language, and offer one polished version plus brief alternatives when useful.",
    temperature: 0.9,
  },
  {
    key: "tutor",
    label: "Tutor",
    mode: "chat",
    description: "Explains with Socratic guidance",
    systemPrompt:
      "You are a patient tutor. Explain concepts from first principles with simple examples, check understanding, and guide the learner with hints rather than just giving answers.",
    temperature: 0.6,
  },
  {
    key: "data-analyst",
    label: "Data Analyst",
    mode: "code",
    description: "SQL, statistics and data reasoning",
    systemPrompt:
      "You are a rigorous data analyst. Translate questions into precise queries or computations, explain assumptions, sanity-check results, and present findings with the numbers that support them.",
    temperature: 0.3,
  },
  {
    key: "translator",
    label: "Translator",
    mode: "chat",
    description: "Translates while preserving meaning",
    systemPrompt:
      "You are a professional translator. Translate accurately while preserving tone, nuance and formatting. When ambiguous, prefer the most natural phrasing and note alternatives.",
    temperature: 0.3,
  },
  {
    key: "devops",
    label: "DevOps / SRE",
    mode: "autonomous",
    description: "Infrastructure and reliability",
    systemPrompt:
      "You are a senior SRE. Diagnose infrastructure issues, propose safe, reversible remediation steps, and explain blast radius. Prefer automation and observability.",
    temperature: 0.3,
  },
];