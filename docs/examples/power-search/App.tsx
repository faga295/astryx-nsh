import { mount, signal } from "nsh";
import { PowerSearch, type PowerSearchFilter } from "astryx-nsh";
function App() {
  const filters = signal<PowerSearchFilter[]>([]);
  return <PowerSearch label="Search projects" filters={filters()} onChange={next=>filters.set(next)}
    config={{name:"projects",contentSearchFieldKey:"name",fields:[{key:"name",label:"Name",
      operators:[{key:"contains",label:"contains",value:{type:"string"}}]}]}} />;
}
mount(App);
