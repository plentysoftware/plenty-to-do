import { useState } from 'react';
import { setSettings, shoppingLists, useData } from '../lib/store';
import { Banner, Icon } from './components';
import { ListView } from './ListView';
import { NewList } from './Lists';

let picked: string | undefined;

/** The Shopping tab: shopping lists as plain tick-off lists (Home Assistant's Shopping List too). */
export function ShoppingScreen() {
  const d = useData();
  const lists = shoppingLists(d);
  const [id, setId] = useState(picked);
  const [adding, setAdding] = useState(false);
  const show = lists.find((l) => l.id === id) ?? lists[0];
  if (!show) {
    return (
      <div className="page">
        <Banner title="Shopping" sub="Tick things off as you go" subIcon="cart" />
        <div className="body">
          <div className="empty">
            <Icon name="cart" size={44} />
            <span>No shopping list yet. Make one here, or mark any list as a shopping list in its options.</span>
          </div>
          <div className="btn-col">
            <button className="btn" onClick={() => setAdding(true)}>
              <Icon name="plus" size={18} /> Make a shopping list
            </button>
            <button className="btn white" onClick={() => setSettings({ shoppingTab: false })}>
              Hide the Shopping tab
            </button>
          </div>
        </div>
        {adding && <NewList kind="shopping" onClose={() => setAdding(false)} />}
      </div>
    );
  }
  return (
    <ListView
      listId={show.id}
      inShoppingTab
      onSwitch={(x) => {
        picked = x;
        setId(x);
      }}
    />
  );
}
