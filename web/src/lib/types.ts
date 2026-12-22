// Mirrors ShoppingItem in server/src/shopping/mod.rs.
export interface ShoppingItem {
  id: number;
  item_name: string;
  quantity: number;
  notes: string | null;
  priority: number;
  added_by: string;
  date_added: string | null;
}
