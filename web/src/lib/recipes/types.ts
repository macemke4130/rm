// Recipe types, matching the Rust structs in server/src/recipes/mod.rs.
export interface RecipeSummary {
  id: number;
  title: string;
}

export interface Recipe extends RecipeSummary {
  source: string | null;
  body: string | null; // HTML, cleaned by the server
  added_by: string;
}

// For searching: lower case, and accents removed so "creme" finds "Crème brûlée".
export const simplify = (text: string) => text.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase();
