import { useState } from 'react';
import { setSettings, shoppingLists, useData } from '../lib/store';
import { Banner, Icon } from './components';
import { Group, NewList } from './Lists';
import { ListView } from './ListView';

/**
 * The Shopping tab: one shopping list opens straight away; several show as notes (or Planner
 * cards), like the Lists screen, and a tap opens one.
 */
export function ShoppingScreen() {
  const d = useData();
  const lists = shoppingLists(d);
  const [adding, setAdding] = useState(false);
  if (lists.length === 1) return <ListView listId={lists[0].id} />;
  return (
    <div className="page">
      <Banner title="Shopping" />
      <main className="scroll">
        <div className="body">
          {lists.length ? (
            <Group title="Your shopping lists" lists={lists} d={d} planner={d.settings.look === 'planner'} />
          ) : (
            <>
              <div className="empty">
                <Icon name="cart" size={44} />
                <span>No shopping list yet. Make one here, or turn any list into a shopping list from its options.</span>
              </div>
              <button className="btn white" onClick={() => setSettings({ shoppingTab: false })}>
                Hide the Shopping tab
              </button>
            </>
          )}
          <button className="add-dashed" onClick={() => setAdding(true)}>
            <Icon name="plus" size={18} /> New shopping list
          </button>
        </div>
      </main>
      {adding && <NewList kind="shopping" onClose={() => setAdding(false)} />}
    </div>
  );
}
